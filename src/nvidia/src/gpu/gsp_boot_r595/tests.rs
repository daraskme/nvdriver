//! End-to-end R595 boot against a simulated GSP-RM that runs inside the host's
//! `delay_us`, sharing the queue block with the CPU side.
extern crate std;
use super::*;
use crate::gpu::gsp_boot::encode_libos_id8;
use crate::gpu::registers::RegisterIo;
use std::boxed::Box;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::vec;
use std::vec::Vec;

type Shared = Rc<RefCell<Vec<u8>>>;

/// CPU view of the queue block.
struct CpuMem(Shared);
impl QueueMem for CpuMem {
    fn len(&self) -> usize {
        self.0.borrow().len()
    }
    fn rd32(&mut self, off: usize) -> Option<u32> {
        self.0.borrow_mut().as_mut_slice().rd32(off)
    }
    fn wr32(&mut self, off: usize, v: u32) -> Option<()> {
        self.0.borrow_mut().as_mut_slice().wr32(off, v)
    }
    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {
        self.0.borrow_mut().as_mut_slice().read(off, dst)
    }
    fn write(&mut self, off: usize, src: &[u8]) -> Option<()> {
        self.0.borrow_mut().as_mut_slice().write(off, src)
    }
}

/// GSP-RM as far as the queues go. Once the host has started it (bootstrap `start`) and
/// `boot_delay` more polls have passed, it creates its status queue, links the command
/// queue, consumes the init RPCs, then sends the scripted events.
struct SimGsp {
    mem: Shared,
    layout: SharedQueueLayout,
    q: GspRpcQueue,
    started: bool,
    booted: bool,
    boot_delay: u32,
    received: Vec<(u32, u32)>,
    script_sent: bool,
    /// Send every scripted event without a body (malformed INIT_DONE test).
    empty_bodies: bool,
    /// (function, rpc sequence, rpc_result) sent once both init RPCs arrived.
    script: Vec<(u32, u32, u32)>,
    elem: Box<[u8; ELEMENT_BUF_BYTES]>,
    /// `rpc_result` GSP answers `UNLOADING_GUEST_DRIVER` with; `None` = never answers.
    unload_result: Option<u32>,
    /// Unrelated events sent ahead of the unload reply.
    unload_pre_events: u32,
    /// A second, duplicate unload reply with this result.
    unload_duplicate: Option<u32>,
    /// `GET_GSP_STATIC_INFO` reply payload (answered with the request's sequence).
    static_reply: Option<Vec<u8>>,
    /// Replies to successive `SET_GUEST_SYSTEM_INFO` requests: (major, minor, private).
    guest_replies: Vec<(u32, u32, u32)>,
    /// An event sent right before the static-info reply.
    static_pre_event: Option<u32>,
    /// Echo server: after `echo_records` records (function `echo_function` then
    /// continuations) arrive, send each payload back with the same function and sequence.
    echo_function: u32,
    echo_records: usize,
    echo_buf: Vec<(u32, u32, Vec<u8>)>,
    /// `rpc_result` per echoed record (default 0).
    echo_results: Vec<u32>,
    /// Set once the unload reply is out: suspended flag and HALTED read back as set.
    halted: bool,
}

impl SimGsp {
    fn tick(&mut self) {
        if !self.started {
            return;
        }
        let shared = self.mem.clone();
        let mut m = shared.borrow_mut();
        let mem = m.as_mut_slice();
        if !self.booted {
            if self.boot_delay > 0 {
                self.boot_delay -= 1;
                return;
            }
            let l = self.layout;
            self.q
                .msgq
                .tx_create(
                    mem,
                    l.statq_offset() as usize,
                    l.statq_size as u32,
                    0x1000,
                    4,
                    12,
                    MSGQ_FLAGS_SWAP_RX,
                )
                .unwrap();
            self.q
                .msgq
                .rx_link(mem, l.cmdq_offset() as usize, l.cmdq_size as u32, 0x1000)
                .unwrap();
            self.booted = true;
            return;
        }
        let mut unload = None;
        let mut static_req = None;
        let mut guest_req = None;
        while let Some((rpc, plen)) = recv_rpc_r595(&mut self.q, mem, &mut self.elem).unwrap() {
            self.received.push((rpc.function, rpc.sequence));
            if self.echo_records > 0
                && (rpc.function == self.echo_function
                    || (rpc.function == func::CONTINUATION_RECORD && !self.echo_buf.is_empty()))
            {
                let body = self.elem[PAYLOAD_OFF..PAYLOAD_OFF + plen].to_vec();
                self.echo_buf.push((rpc.function, rpc.sequence, body));
            }
            if rpc.function == func::SET_GUEST_SYSTEM_INFO {
                guest_req = Some(rpc.sequence);
            }
            if rpc.function == func::UNLOADING_GUEST_DRIVER {
                unload = Some(rpc.sequence);
            }
            if rpc.function == func::GET_GSP_STATIC_INFO {
                static_req = Some(rpc.sequence);
            }
        }
        if self.echo_records > 0 && self.echo_buf.len() == self.echo_records {
            let results = core::mem::take(&mut self.echo_results);
            for (i, (f, seq, body)) in core::mem::take(&mut self.echo_buf).into_iter().enumerate() {
                self.send_event(mem, f, seq, results.get(i).copied().unwrap_or(0), &body);
            }
            self.echo_records = 0;
            return;
        }
        if let Some(seq) = guest_req {
            if !self.guest_replies.is_empty() {
                let (maj, min, private) = self.guest_replies.remove(0);
                let mut body = vec![0u8; 0x318];
                body[0..4].copy_from_slice(&maj.to_le_bytes());
                body[4..8].copy_from_slice(&min.to_le_bytes());
                let mut rpc = RpcHeader::request(func::SET_GUEST_SYSTEM_INFO, 0x318, seq, 0);
                rpc.rpc_result = 0;
                rpc.rpc_result_private = private;
                self.elem.fill(0);
                rpc.encode(&mut self.elem[RPC_OFF..PAYLOAD_OFF]).unwrap();
                self.elem[PAYLOAD_OFF..PAYLOAD_OFF + 0x318].copy_from_slice(&body);
                self.q.send(mem, &mut self.elem).unwrap();
                return;
            }
        }
        if let (Some(seq), Some(body)) = (static_req, self.static_reply.clone()) {
            if let Some(ev) = self.static_pre_event {
                self.send_event(mem, ev, 0, 0, &[]);
            }
            self.send_event(mem, event::GSP_POST_NOCAT_RECORD, 0, 0, &[]);
            self.send_event(mem, func::GET_GSP_STATIC_INFO, seq, 0, &body);
            return;
        }
        if let (Some(seq), Some(res)) = (unload, self.unload_result) {
            // Unrelated events first: the host must skip them while waiting for the reply.
            for _ in 0..self.unload_pre_events {
                self.send_event(mem, event::GSP_POST_NOCAT_RECORD, 0, 0, &[]);
            }
            self.send_event(mem, func::UNLOADING_GUEST_DRIVER, seq, res, &[]);
            if let Some(dup) = self.unload_duplicate {
                self.send_event(mem, func::UNLOADING_GUEST_DRIVER, seq, dup, &[]);
            }
            self.halted = true;
            return;
        }
        if self.received.len() >= 2 && !self.script_sent {
            for (f, seq, res) in self.script.clone() {
                // A sequencer payload that would write 0xCAFEBABE to 0x1234 if executed.
                let mut payload = vec![0u8; 0x28 + 12];
                payload[0..4].copy_from_slice(&4u32.to_le_bytes());
                payload[4..8].copy_from_slice(&3u32.to_le_bytes());
                payload[0x2c..0x30].copy_from_slice(&0x0000_1234u32.to_le_bytes());
                payload[0x30..0x34].copy_from_slice(&0xCAFE_BABEu32.to_le_bytes());
                let body: &[u8] = match f {
                    event::GSP_RUN_CPU_SEQUENCER => &payload,
                    event::GSP_INIT_DONE => &[1], // bIsD3Hot
                    event::GSP_LOCKDOWN_NOTICE => &[1],
                    _ => &[],
                };
                let body = if self.empty_bodies { &[][..] } else { body };
                self.send_event(mem, f, seq, res, body);
            }
            self.script_sent = true;
        }
    }

    /// Queues a one-byte event whose RPC header carries `version` / `signature`.
    fn inject_raw_header_event(&mut self, function: u32, version: u32, signature: u32) -> u32 {
        let mut rpc = RpcHeader::request(function, 1, 0, 0);
        rpc.header_version = version;
        rpc.signature = signature;
        self.elem.fill(0);
        rpc.encode(&mut self.elem[RPC_OFF..PAYLOAD_OFF]).unwrap();
        let shared = self.mem.clone();
        let mut m = shared.borrow_mut();
        self.q.send(&mut m[..], &mut self.elem).unwrap()
    }

    fn send_event(&mut self, mem: &mut [u8], function: u32, seq: u32, result: u32, payload: &[u8]) {
        let mut rpc = RpcHeader::request(function, payload.len() as u32, seq, 0);
        rpc.rpc_result = result;
        rpc.rpc_result_private = result;
        self.elem.fill(0);
        rpc.encode(&mut self.elem[RPC_OFF..PAYLOAD_OFF]).unwrap();
        self.elem[PAYLOAD_OFF..PAYLOAD_OFF + payload.len()].copy_from_slice(payload);
        self.q.send(mem, &mut self.elem).unwrap();
    }
}

struct Host {
    /// Every read returns all ones (surprise removal / PRI error).
    dead_bus: bool,
    /// Every read returns this PRI error code.
    pri_error: Option<u32>,
    /// Halted, but LibOS never sets the "processor suspended" mailbox flag.
    no_suspend_flag: bool,
    regs: BTreeMap<u32, u32>,
    writes: Vec<(u32, u32)>,
    gsp: SimGsp,
    delays: u32,
}

impl RegisterIo for Host {
    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
        if self.dead_bus {
            return Ok(u32::MAX);
        }
        if let Some(v) = self.pri_error {
            return Ok(v);
        }
        if self.gsp.halted {
            match offset {
                NV_PGSP_FALCON_MAILBOX0 if !self.no_suspend_flag => return Ok(PROCESSOR_SUSPENDED),
                NV_PGSP_RISCV_CPUCTL => return Ok(CPUCTL_HALTED),
                _ => {}
            }
        }
        Ok(*self.regs.get(&offset).unwrap_or(&0))
    }
    fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
        self.regs.insert(offset, value);
        self.writes.push((offset, value));
        Ok(())
    }
}

impl SequencerHost for Host {
    fn delay_us(&mut self, _us: u32) {
        self.delays += 1;
        self.gsp.tick();
    }
    fn store_reg(&mut self, _index: u32, _value: u32) -> Result<(), NvStatus> {
        Ok(())
    }
    fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
        Ok(())
    }
}

/// Records the order of bootstrap steps relative to the queued RPCs.
#[derive(Default)]
struct SimBootstrap {
    log: Vec<(&'static str, usize)>,
    fail_start: bool,
}

impl R595Bootstrap<Host> for SimBootstrap {
    fn start(&mut self, host: &mut Host) -> Result<(), NvStatus> {
        self.log.push(("start", host.writes.len()));
        if self.fail_start {
            return Err(NvStatus(0x55));
        }
        host.gsp.started = true;
        Ok(())
    }
    fn confirm_running(&mut self, host: &mut Host) -> Result<(), NvStatus> {
        self.log.push(("confirm", host.writes.len()));
        Ok(())
    }
}

const DMA: R595BootDma = R595BootDma {
    queue_block: 0x40_0000_0000,
    libos_args: 0x41_2345_6000,
    rmargs: 0x42_0000_0000,
    logs: [
        0x50_0000_0000,
        0x51_0000_0000,
        0x52_0000_0000,
        0,
        0,
        0,
        0,
        0,
    ],
    state_monitor: 0x43_0000_0000,
};

const POLLS: R595Polls = R595Polls {
    send: 100,
    link: 10_000,
    init_done: 10_000,
};

struct Rig {
    host: Host,
    cpu: CpuMem,
    q: GspRpcQueue,
    layout: SharedQueueLayout,
    libos: Box<[u8; LIBOS_INIT_ARGS_BYTES]>,
    rmargs: Box<[u8; LIBOS_INIT_ARGS_BYTES]>,
    elem: Box<[u8; ELEMENT_BUF_BYTES]>,
}

fn rig(family: GspFirmwareChipFamily, boot_delay: u32, script: Vec<(u32, u32, u32)>) -> Rig {
    let layout = SharedQueueLayout::silicon_default();
    let shared: Shared = Rc::new(RefCell::new(vec![0u8; layout.total_bytes() as usize]));
    let mut cpu = CpuMem(shared.clone());
    let mut libos = Box::new([0u8; LIBOS_INIT_ARGS_BYTES]);
    let mut rmargs = Box::new([0u8; LIBOS_INIT_ARGS_BYTES]);
    let mut q = GspRpcQueue::new();
    prepare_r595_boot_memory(
        family,
        &layout,
        &DMA,
        0,
        &mut cpu,
        &mut libos,
        &mut rmargs,
        &mut q,
    )
    .unwrap();
    let host = Host {
        dead_bus: false,
        pri_error: None,
        no_suspend_flag: false,
        regs: BTreeMap::new(),
        writes: Vec::new(),
        delays: 0,
        gsp: SimGsp {
            mem: shared,
            layout,
            q: GspRpcQueue::new(),
            started: false,
            booted: false,
            boot_delay,
            received: Vec::new(),
            script_sent: false,
            empty_bodies: false,
            script,
            elem: Box::new([0; ELEMENT_BUF_BYTES]),
            unload_result: Some(0),
            unload_pre_events: 1,
            unload_duplicate: None,
            static_reply: None,
            guest_replies: Vec::new(),
            static_pre_event: None,
            echo_function: 0,
            echo_records: 0,
            echo_buf: Vec::new(),
            echo_results: Vec::new(),
            halted: false,
        },
    };
    Rig {
        host,
        cpu,
        q,
        layout,
        libos,
        rmargs,
        elem: Box::new([0; ELEMENT_BUF_BYTES]),
    }
}

const RPCS: R595InitRpcs<'static> = R595InitRpcs {
    system_info: &[0x11; 24],
    registry: &[0x22; 12],
};

fn boot(r: &mut Rig, b: &mut SimBootstrap) -> Result<R595InitDone, NvStatus> {
    execute_gsp_boot_r595(
        &mut r.host,
        b,
        RPCS,
        &mut r.q,
        &mut r.cpu,
        &r.layout,
        &mut r.elem,
        POLLS,
    )
}

#[test]
fn prepared_memory_points_gsp_at_queues_and_args() {
    let r = rig(GspFirmwareChipFamily::Ga10x, 0, vec![]);
    let mem = r.cpu.0.borrow();
    let u64_at = |b: &[u8], o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap());
    // Page table: entry i = block + i * 4 KiB, 129 entries.
    assert_eq!(u64_at(&mem, 0), DMA.queue_block);
    assert_eq!(u64_at(&mem, 128 * 8), DMA.queue_block + 128 * 0x1000);
    assert_eq!(u64_at(&mem, 129 * 8), 0);
    // Command queue header at the page-table size.
    let cq = r.layout.cmdq_offset() as usize;
    assert_eq!(
        u32::from_le_bytes(mem[cq + 12..cq + 16].try_into().unwrap()),
        63
    ); // msgCount
       // RMARGS -> queue block; LibOS page: GA10x is LibOS3, 7 task logs + LOGKRNL + RMARGS.
    assert_eq!(u64_at(&r.rmargs[..], 0), DMA.queue_block);
    assert_eq!(u64_at(&r.libos[..], 8 * 32), encode_libos_id8(b"RMARGS"));
    assert_eq!(u64_at(&r.libos[..], 8 * 32 + 8), DMA.rmargs);
}

#[test]
fn boots_to_init_done_with_stock_ordering_and_sequences() {
    let script = vec![
        (event::GSP_RUN_CPU_SEQUENCER, 0, 0),
        (event::GSP_POST_NOCAT_RECORD, 0, 0),
        (event::GSP_LOCKDOWN_NOTICE, 0, 0),
        (event::GSP_INIT_DONE, 0, 0),
    ];
    let mut r = rig(GspFirmwareChipFamily::Tu10x, 5, script);
    let mut b = SimBootstrap::default();
    let done = boot(&mut r, &mut b).unwrap();
    // start before the RPCs (no doorbell yet), confirm after both doorbells.
    assert_eq!(b.log, vec![("start", 0), ("confirm", 2)]);
    // Both init RPCs arrived in order with RPC sequence 0 (asynchronous sends).
    assert_eq!(
        r.host.gsp.received,
        vec![(func::GSP_SET_SYSTEM_INFO, 0), (func::SET_REGISTRY, 0)]
    );
    // 595 has no CPU sequencer: its payload must not be executed.
    assert_eq!(r.host.regs.get(&0x0000_1234), None);
    assert_eq!(
        done,
        R595InitDone {
            nocat_records_seen: 1,
            other_events: 1,
            is_d3hot: true,
            in_lockdown: true,
            pfm_state_sync_events: 0,
            next_rpc_sequence: 0,
            reset_required_events: 0,
            load_exec_requests: 0,
            last_load_exec: 0,
        }
    );
    // Doorbell: QUEUE_HEAD(0) written with 0, once per command.
    let doorbells: Vec<_> = r
        .host
        .writes
        .iter()
        .filter(|w| w.0 == NV_PGSP_QUEUE_HEAD_0)
        .collect();
    assert_eq!(doorbells.len(), 2);
    assert!(doorbells.iter().all(|w| w.1 == 0));
    // Status queue linking had to wait for the simulated GSP.
    assert!(r.host.delays >= 5);
}

#[test]
fn init_done_error_is_returned() {
    let mut r = rig(
        GspFirmwareChipFamily::Tu10x,
        0,
        vec![(event::GSP_INIT_DONE, 0, 0x55)],
    );
    assert_eq!(
        boot(&mut r, &mut SimBootstrap::default()),
        Err(NvStatus(0x55))
    );
}

#[test]
fn init_done_with_nonzero_sequence_is_not_the_boot_reply() {
    let mut r = rig(
        GspFirmwareChipFamily::Tu10x,
        0,
        vec![(event::GSP_INIT_DONE, 1, 0)],
    );
    assert_eq!(
        boot(&mut r, &mut SimBootstrap::default()),
        Err(NvStatus(0x65))
    );
}

#[test]
fn host_service_boot_events_are_recorded_and_the_wait_goes_on() {
    // Stock logs a failed event handler and keeps polling.
    for f in [
        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER,
        event::GSP_LOAD_EXEC_HS_BINARY,
    ] {
        let mut r = rig(
            GspFirmwareChipFamily::Tu10x,
            0,
            vec![(f, 0, 0), (event::GSP_INIT_DONE, 0, 0)],
        );
        let done = boot(&mut r, &mut SimBootstrap::default()).unwrap();
        assert_eq!(done.load_exec_requests, 1);
        assert_eq!(done.last_load_exec, f);
        assert_eq!(done.other_events, 0);
    }
}

#[test]
fn gsp_that_never_starts_times_out_linking() {
    let mut r = rig(GspFirmwareChipFamily::Tu10x, u32::MAX, vec![]);
    assert_eq!(
        boot(&mut r, &mut SimBootstrap::default()),
        Err(NvStatus(0x65))
    );
}

#[test]
fn failed_start_queues_nothing() {
    let mut r = rig(GspFirmwareChipFamily::Tu10x, 0, vec![]);
    let mut b = SimBootstrap {
        fail_start: true,
        ..Default::default()
    };
    assert_eq!(boot(&mut r, &mut b), Err(NvStatus(0x55)));
    assert!(r.host.writes.is_empty());
    assert_eq!(r.q.tx_seq, 0);
}

#[test]
fn usable_fb_size_follows_595_hals() {
    // GB202 (RTX PRO 6000, 96 GiB): VBIOS-published MiB.
    let mut gb = |a: u32| {
        if a == NV_USABLE_FB_SIZE_IN_MB {
            Ok(97_887)
        } else {
            Ok(0xdead)
        }
    };
    assert_eq!(
        usable_fb_size_595(GspFirmwareChipFamily::Gb20x, &mut gb),
        Ok(97_887u64 << 20)
    );
    // TU102: mag 11, scale 10 -> 11 GiB; with ECC 15/16 of it.
    let mut tu = |_| Ok((1u32 << 30) | (11 << 4) | 10);
    assert_eq!(
        usable_fb_size_595(GspFirmwareChipFamily::Tu10x, &mut tu),
        Ok((11u64 << 30) / 16 * 15)
    );
    let mut tu_no_ecc = |_| Ok((11u32 << 4) | 10);
    assert_eq!(
        usable_fb_size_595(GspFirmwareChipFamily::Tu10x, &mut tu_no_ecc),
        Ok(11u64 << 30)
    );
    let mut zero = |_| Ok(0u32);
    assert!(usable_fb_size_595(GspFirmwareChipFamily::Ga10x, &mut zero).is_err());
}

#[test]
fn blackwell_y_and_rubin_families_follow_595() {
    use crate::gpu::chip_arch::BootId;
    use crate::gpu::gsp_rpc::GspAbiVersion;
    // GB20B and GB20C are gb20y; GB202 stays gb20x.
    for (boot42, fam) in [
        (0x1b20_0000u32, GspFirmwareChipFamily::Gb20x),
        (0x1bb0_0000, GspFirmwareChipFamily::Gb20y),
        (0x1bc0_0000, GspFirmwareChipFamily::Gb20y),
    ] {
        let b = BootId::from_pmc_boot(boot42 | 0xa1, boot42);
        assert_eq!(GspFirmwareChipFamily::from_boot_id(&b), fam, "{boot42:#x}");
    }
    // 595 has no Rubin: R595 payload sizing refuses it before touching the container.
    let rubin = BootId::from_pmc_boot(0x1c20_00a1, 0x1c20_0000);
    assert!(rubin.profile().is_some());
    assert_eq!(
        crate::gpu::gsp_transport::boot_payload_sizes(&[], rubin, false, GspAbiVersion::R595),
        Err(NvStatus::NOT_SUPPORTED)
    );
}

#[test]
fn header_only_init_done_is_rejected() {
    // An INIT_DONE without its `rpc_init_done_v17_00` body is malformed.
    let mut r = rig(GspFirmwareChipFamily::Tu10x, 0, vec![(0x1001, 0, 0)]);
    r.host.gsp.script = vec![(event::GSP_INIT_DONE, 0, 0)];
    r.host.gsp.empty_bodies = true;
    assert_eq!(
        boot(&mut r, &mut SimBootstrap::default()),
        Err(NvStatus(0x25))
    );
}

#[test]
fn fw_heap_sizes_follow_595() {
    const MIB: u64 = 1 << 20;
    // GB202, 96 GiB: 22 + 14 + 9 + 96 = 141 MiB; non-WPR 3 MiB.
    assert_eq!(
        fw_heap_sizes_595(GspFirmwareChipFamily::Gb20x, 97_887 * MIB),
        Some((141 * MIB, 3 * MIB))
    );
    // AD102, 24 GiB: 22 + 8 + 3 + 96 = 129 MiB.
    assert_eq!(
        fw_heap_sizes_595(GspFirmwareChipFamily::Ad10x, 24 << 30),
        Some((129 * MIB, MIB))
    );
    // TU102 (LibOS 2), 11 GiB: 0 + 8 + 2 + 96 = 106 MiB.
    assert_eq!(
        fw_heap_sizes_595(GspFirmwareChipFamily::Tu10x, 11 << 30),
        Some((106 * MIB, MIB))
    );
    // GH100 non-WPR is 2 MiB.
    assert_eq!(
        fw_heap_sizes_595(GspFirmwareChipFamily::Gh100, 80 << 30).map(|v| v.1),
        Some(2 * MIB)
    );
}

const UNLOAD_POLLS: R595UnloadPolls = R595UnloadPolls {
    send: 100,
    reply: 1000,
    suspend: 1000,
    halt: 1000,
};

fn booted_rig() -> Rig {
    let mut r = rig(
        GspFirmwareChipFamily::Gb20x,
        0,
        vec![(event::GSP_INIT_DONE, 0, 0)],
    );
    boot(&mut r, &mut SimBootstrap::default()).unwrap();
    r
}

#[test]
fn unload_sends_rpc_then_waits_for_suspend_and_halt() {
    let mut r = booted_rig();
    let u = unload_gsp_rm_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut R595Rpc::default(),
        UNLOAD_POLLS,
    );
    assert_eq!(
        u,
        R595Unload {
            status: Ok(()),
            halted: true,
            suspended: true
        }
    );
    let g = &r.host.gsp;
    assert_eq!(g.received.last(), Some(&(func::UNLOADING_GUEST_DRIVER, 0)));
    assert!(g.halted);
    // Doorbell rang once more for the unload RPC (two init RPCs + one).
    let bells = r
        .host
        .writes
        .iter()
        .filter(|w| w.0 == NV_PGSP_QUEUE_HEAD_0)
        .count();
    assert_eq!(bells, 3);
}

#[test]
fn unload_error_reply_is_returned_after_teardown_waits() {
    let mut r = booted_rig();
    r.host.gsp.unload_result = Some(0x1f);
    assert_eq!(
        unload_gsp_rm_r595(
            &mut r.host,
            &mut r.q,
            &mut r.cpu,
            &mut r.elem,
            &mut R595Rpc::default(),
            UNLOAD_POLLS
        ),
        // An RPC error still reports the observed halt, so the buffers can be released.
        R595Unload {
            status: Err(NvStatus(0x1f)),
            halted: true,
            suspended: true
        }
    );
}

#[test]
fn silent_gsp_times_out_the_unload() {
    let mut r = booted_rig();
    r.host.gsp.unload_result = None;
    assert_eq!(
        unload_gsp_rm_r595(
            &mut r.host,
            &mut r.q,
            &mut r.cpu,
            &mut r.elem,
            &mut R595Rpc::default(),
            UNLOAD_POLLS
        ),
        R595Unload {
            status: Err(NV_ERR_TIMEOUT),
            halted: false,
            suspended: false
        }
    );
}

#[test]
fn all_ones_reads_never_count_as_halted() {
    let mut r = booted_rig();
    r.host.gsp.unload_result = Some(0x1f);
    r.host.dead_bus = true;
    let u = unload_gsp_rm_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut R595Rpc::default(),
        UNLOAD_POLLS,
    );
    assert!(!u.halted && !u.suspended);
    assert!(u.status.is_err());
}

#[test]
fn missed_suspend_with_valid_halt_is_success() {
    let mut r = booted_rig();
    r.host.no_suspend_flag = true;
    let u = unload_gsp_rm_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut R595Rpc::default(),
        UNLOAD_POLLS,
    );
    assert_eq!(u.status, Ok(()));
    assert!(u.halted && !u.suspended);
}

#[test]
fn paged_queue_block_lists_each_page_and_points_rmargs_at_page_zero() {
    let layout = SharedQueueLayout::silicon_default();
    let mut cpu = vec![0u8; layout.total_bytes() as usize];
    let mut libos = Box::new([0u8; LIBOS_INIT_ARGS_BYTES]);
    let mut rmargs = Box::new([0u8; LIBOS_INIT_ARGS_BYTES]);
    let mut q = GspRpcQueue::new();
    // Scattered pages, in descending order.
    let pa = |i: u64| 0x80_0000_0000 - i * 0x3000;
    let dma = R595BootDma {
        queue_block: pa(0),
        ..DMA
    };
    prepare_r595_boot_memory_paged(
        GspFirmwareChipFamily::Gb20x,
        &layout,
        &dma,
        0,
        &mut cpu[..],
        &mut libos,
        &mut rmargs,
        &mut q,
        &pa,
    )
    .unwrap();
    let u64_at = |b: &[u8], o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap());
    for i in 0..u64::from(layout.page_table_entry_count) {
        assert_eq!(u64_at(&cpu, (i * 8) as usize), pa(i));
    }
    assert_eq!(u64_at(&rmargs[..], 0), pa(0));
    // A queue_block that is not page 0 is refused.
    let bad = R595BootDma {
        queue_block: pa(1),
        ..DMA
    };
    assert_eq!(
        prepare_r595_boot_memory_paged(
            GspFirmwareChipFamily::Gb20x,
            &layout,
            &bad,
            0,
            &mut cpu[..],
            &mut libos,
            &mut rmargs,
            &mut q,
            &pa,
        ),
        Err(NvStatus::INVALID_ARGUMENT)
    );
}

#[test]
fn large_registry_goes_out_as_continuation_records_with_counted_sequences() {
    let mut r = rig(
        GspFirmwareChipFamily::Gb20x,
        0,
        vec![(event::GSP_INIT_DONE, 0, 0)],
    );
    let big = vec![0x5au8; 70_000];
    let rpcs = R595InitRpcs {
        system_info: &[0x11; 24],
        registry: &big,
    };
    let done = execute_gsp_boot_r595(
        &mut r.host,
        &mut SimBootstrap::default(),
        rpcs,
        &mut r.q,
        &mut r.cpu,
        &r.layout,
        &mut r.elem,
        POLLS,
    )
    .unwrap();
    // First record: 0xffd0 - 0x20 header = 65 456 payload bytes, then the 4 544 remaining.
    assert_eq!(
        r.host.gsp.received[..3],
        [
            (func::GSP_SET_SYSTEM_INFO, 0),
            (func::SET_REGISTRY, 0),
            (func::CONTINUATION_RECORD, 1)
        ]
    );
    assert_eq!(done.next_rpc_sequence, 2);
    assert_eq!(MAX_RPC_BYTES - RPC_HEADER_BYTES, 65_456);
}

#[test]
fn pri_error_reads_never_count_as_halted() {
    let mut r = booted_rig();
    // 0xbadf4110: bit 4 (HALTED) and bit 31 (suspended) both set in a PRI error code.
    r.host.pri_error = Some(0xbadf_4110 | 0x8000_0000);
    let u = unload_gsp_rm_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut R595Rpc::default(),
        UNLOAD_POLLS,
    );
    assert!(!u.halted);
    assert!(valid_reg_read(0x10) && !valid_reg_read(0xbadf_4110) && !valid_reg_read(u32::MAX));
}

/// A host with a clock that only moves when it delays.
struct ClockHost {
    t: Option<u64>,
}
impl RegisterIo for ClockHost {
    fn read32(&mut self, _a: u32) -> Result<u32, NvStatus> {
        Ok(0)
    }
    fn write32(&mut self, _a: u32, _v: u32) -> Result<(), NvStatus> {
        Ok(())
    }
}
impl SequencerHost for ClockHost {
    fn delay_us(&mut self, us: u32) {
        if let Some(t) = self.t.as_mut() {
            *t += u64::from(us);
        }
    }
    fn store_reg(&mut self, _i: u32, _v: u32) -> Result<(), NvStatus> {
        Ok(())
    }
    fn core_op(&mut self, _o: u32) -> Result<(), NvStatus> {
        Ok(())
    }
    fn now_us(&mut self) -> Option<u64> {
        self.t
    }
}

#[test]
fn deadline_is_wall_clock_when_the_host_has_one() {
    // With a clock, checks without delay do not use up the budget (event storms), and the
    // poll count is irrelevant; time alone ends the wait.
    let mut h = ClockHost { t: Some(1_000) };
    let mut d = crate::gpu::gsp_sequencer::Deadline::new(&mut h, 50, 1);
    for _ in 0..1000 {
        assert!(!d.expired(&mut h));
    }
    h.delay_us(49);
    assert!(!d.expired(&mut h));
    h.delay_us(1);
    assert!(d.expired(&mut h));
    // Without a clock, the poll count decides.
    let mut h = ClockHost { t: None };
    let mut d = crate::gpu::gsp_sequencer::Deadline::new(&mut h, 50, 3);
    assert!(!d.expired(&mut h) && !d.expired(&mut h) && !d.expired(&mut h));
    assert!(d.expired(&mut h));
}

#[test]
fn final_drain_finds_init_done_behind_an_event_after_the_deadline() {
    let mut r = rig(
        GspFirmwareChipFamily::Gb20x,
        0,
        vec![
            (event::GSP_POST_NOCAT_RECORD, 0, 0),
            (event::GSP_INIT_DONE, 0, 0),
        ],
    );
    // Link and boot normally, but give the INIT_DONE wait a single poll: the event spends
    // it, and the already queued INIT_DONE must still be taken by the final drain.
    let polls = R595Polls {
        init_done: 1,
        ..POLLS
    };
    let done = execute_gsp_boot_r595(
        &mut r.host,
        &mut SimBootstrap::default(),
        RPCS,
        &mut r.q,
        &mut r.cpu,
        &r.layout,
        &mut r.elem,
        polls,
    )
    .unwrap();
    assert_eq!(done.nocat_records_seen, 1);
}

#[test]
fn unload_reply_behind_events_is_found_by_the_final_drain() {
    let mut r = booted_rig();
    r.host.gsp.unload_pre_events = 3;
    // One reply poll: the events use up the budget before the reply is reached.
    let polls = R595UnloadPolls {
        reply: 1,
        ..UNLOAD_POLLS
    };
    let u = unload_gsp_rm_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut R595Rpc::default(),
        polls,
    );
    assert_eq!(u.status, Ok(()));
}

#[test]
fn first_matching_unload_reply_is_terminal() {
    let mut r = booted_rig();
    // GSP answers with a timeout result, then (bogusly) again with success.
    r.host.gsp.unload_result = Some(NV_ERR_TIMEOUT.0);
    r.host.gsp.unload_duplicate = Some(0);
    let u = unload_gsp_rm_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut R595Rpc::default(),
        UNLOAD_POLLS,
    );
    assert_eq!(u.status, Err(NV_ERR_TIMEOUT));
    assert!(u.halted);
}

#[test]
fn teardown_parks_only_published_unconfirmed_boots() {
    use R595Teardown::*;
    assert_eq!(r595_teardown(false, false, false), Release); // COT never sent
    assert_eq!(r595_teardown(true, true, false), Release); // valid HALTED
    assert_eq!(r595_teardown(true, false, true), Release); // confirmed reset
    assert_eq!(r595_teardown(true, false, false), Park); // published, unknown
}

#[test]
fn gsp_static_info_is_requested_with_the_counted_sequence_and_decoded() {
    use crate::gpu::gsp_static_info_595::*;
    let mut r = booted_rig();
    let mut body = vec![0u8; GSP_STATIC_CONFIG_INFO_595_BYTES];
    body[0x540..0x548].copy_from_slice(&(96u64 << 30).to_le_bytes()); // fb_length
    body[0x548..0x548 + 31].copy_from_slice(b"NVIDIA RTX PRO 6000 Blackwell W");
    body[0x5e0..0x5e8].copy_from_slice(&0x1234_5000u64.to_le_bytes()); // bar1PdeBase
    body[0x600..0x604].copy_from_slice(&0xc1d0_0001u32.to_le_bytes()); // hInternalClient
    body[0x604..0x608].copy_from_slice(&0x5c00_0001u32.to_le_bytes());
    body[0x608..0x60c].copy_from_slice(&0x5c00_0002u32.to_le_bytes());
    body[0x628..0x630].copy_from_slice(&0x17_7fe0_0000u64.to_le_bytes()); // frtsOffset
    r.host.gsp.static_reply = Some(body);
    let mut st = R595Rpc::default();
    let mut info = GspStaticInfo595::default();
    get_gsp_static_info_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut st,
        100,
        1000,
        &mut info,
    )
    .unwrap();
    assert_eq!(st.sequence, 1);
    assert_eq!(
        r.host.gsp.received.last(),
        Some(&(func::GET_GSP_STATIC_INFO, 0))
    );
    assert_eq!(info.fb_length, 96 << 30);
    assert!(info.gpu_name.starts_with(b"NVIDIA RTX PRO 6000"));
    assert_eq!(
        (
            info.h_internal_client,
            info.h_internal_device,
            info.h_internal_subdevice
        ),
        (0xc1d0_0001, 0x5c00_0001, 0x5c00_0002)
    );
    assert_eq!(info.bar1_pde_base, 0x1234_5000);
    assert_eq!(info.frts_offset, 0x17_7fe0_0000);
    // The unload that follows uses the next sequence.
    let u = unload_gsp_rm_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut st,
        UNLOAD_POLLS,
    );
    assert_eq!(u.status, Ok(()));
    assert_eq!(
        r.host.gsp.received.last(),
        Some(&(func::UNLOADING_GUEST_DRIVER, 1))
    );
}

#[test]
fn short_gsp_static_info_reply_is_invalid_data() {
    use crate::gpu::gsp_static_info_595::*;
    let mut r = booted_rig();
    r.host.gsp.static_reply = Some(vec![0u8; 0x100]);
    let mut st = R595Rpc::default();
    assert_eq!(
        get_gsp_static_info_r595(
            &mut r.host,
            &mut r.q,
            &mut r.cpu,
            &mut r.elem,
            &mut st,
            100,
            1000,
            &mut GspStaticInfo595::default()
        ),
        Err(NvStatus(0x25))
    );
}

/// `NV_RS_STATIC_INFO_HEX=<file>`: decode C-built `GspStaticConfigInfo` bytes for
/// `tools/oracle_gsp_595.py` and print the decoded fields.
#[test]
fn dump_static_info_for_oracle() {
    use crate::gpu::gsp_static_info_595::*;
    let Some(path) = std::env::var_os("NV_RS_STATIC_INFO_HEX") else {
        return;
    };
    let hex = std::fs::read_to_string(path).unwrap();
    let b: Vec<u8> = (0..hex.trim().len() / 2)
        .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
        .collect();
    let i = GspStaticInfo595::decode(&b).unwrap();
    let name = |n: &[u8]| {
        n.iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c as char)
            .collect::<std::string::String>()
    };
    for (k, v) in [
        ("fb_length", std::format!("{:#x}", i.fb_length)),
        ("gpuNameString", name(&i.gpu_name)),
        ("gpuShortNameString", name(&i.gpu_short_name)),
        (
            "bIsMigSupported",
            std::format!("{}", i.is_mig_supported as u8),
        ),
        ("bar1PdeBase", std::format!("{:#x}", i.bar1_pde_base)),
        ("bar2PdeBase", std::format!("{:#x}", i.bar2_pde_base)),
        ("bVbiosValid", std::format!("{}", i.vbios_valid as u8)),
        ("vbiosSubVendor", std::format!("{:#x}", i.vbios_sub_vendor)),
        ("vbiosSubDevice", std::format!("{:#x}", i.vbios_sub_device)),
        (
            "hInternalClient",
            std::format!("{:#x}", i.h_internal_client),
        ),
        (
            "hInternalDevice",
            std::format!("{:#x}", i.h_internal_device),
        ),
        (
            "hInternalSubdevice",
            std::format!("{:#x}", i.h_internal_subdevice),
        ),
        (
            "bSelfHostedMode",
            std::format!("{}", i.self_hosted_mode as u8),
        ),
        (
            "fwWprLayoutOffset.nonWprHeapOffset",
            std::format!("{:#x}", i.non_wpr_heap_offset),
        ),
        (
            "fwWprLayoutOffset.frtsOffset",
            std::format!("{:#x}", i.frts_offset),
        ),
        (
            "bSystemRebootRequired",
            std::format!("{}", i.system_reboot_required as u8),
        ),
    ] {
        std::println!("ORACLE\t{k}\t{v}");
    }
    std::println!("ORACLE\tsizeof\t{:#x}", GSP_STATIC_CONFIG_INFO_595_BYTES);
}

#[test]
fn post_init_sequence_is_guest_info_then_static_info_then_unload() {
    use crate::gpu::gsp_guest_info_595::*;
    use crate::gpu::gsp_static_info_595::*;
    let mut r = booted_rig();
    r.host.gsp.guest_replies = vec![(VGX_MAJOR, VGX_MINOR, 0)];
    r.host.gsp.static_reply = Some(vec![0u8; GSP_STATIC_CONFIG_INFO_595_BYTES]);
    let mut st = R595Rpc::default();
    let mut scratch = Box::new([0u8; SET_GUEST_SYSTEM_INFO_595_BYTES]);
    let v = set_guest_system_info_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut st,
        &mut scratch,
        100,
        1000,
    )
    .unwrap();
    assert_eq!(v, (VGX_MAJOR, VGX_MINOR));
    let mut info = GspStaticInfo595::default();
    get_gsp_static_info_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut st,
        100,
        1000,
        &mut info,
    )
    .unwrap();
    let u = unload_gsp_rm_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut st,
        UNLOAD_POLLS,
    );
    assert_eq!(u.status, Ok(()));
    let sent: Vec<_> = r.host.gsp.received[2..].to_vec(); // after the two init RPCs
    assert_eq!(
        sent,
        vec![
            (func::SET_GUEST_SYSTEM_INFO, 0),
            (func::GET_GSP_STATIC_INFO, 1),
            (func::UNLOADING_GUEST_DRIVER, 2)
        ]
    );
}

#[test]
fn guest_info_version_mismatch_is_retried_with_the_hosts_version() {
    use crate::gpu::gsp_guest_info_595::*;
    let mut r = booted_rig();
    // Host answers "error, use 0x2c.0x01", then accepts that.
    r.host.gsp.guest_replies = vec![(0x2c, 0x01, 0x1f), (0x2c, 0x01, 0)];
    let mut st = R595Rpc::default();
    let mut scratch = Box::new([0u8; SET_GUEST_SYSTEM_INFO_595_BYTES]);
    let v = set_guest_system_info_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut st,
        &mut scratch,
        100,
        1000,
    )
    .unwrap();
    assert_eq!(v, (0x2c, 0x01));
    assert_eq!(st.sequence, 2); // the retry is a second counted RPC
    assert_eq!(&scratch[..8], &[0x2c, 0, 0, 0, 0x01, 0, 0, 0]);
    // A host older than the minimum supported version is an error, no retry.
    let mut r = booted_rig();
    r.host.gsp.guest_replies = vec![(0x20, 0x00, 0x1f)];
    let mut st = R595Rpc::default();
    assert_eq!(
        set_guest_system_info_r595(
            &mut r.host,
            &mut r.q,
            &mut r.cpu,
            &mut r.elem,
            &mut st,
            &mut scratch,
            100,
            1000,
        ),
        Err(NvStatus(0x1f))
    );
    assert_eq!(st.sequence, 1);
}

#[test]
fn guest_info_payload_layout() {
    use crate::gpu::gsp_guest_info_595::*;
    let mut b = [0xeeu8; SET_GUEST_SYSTEM_INFO_595_BYTES];
    encode_guest_system_info(VGX_MAJOR, VGX_MINOR, &mut b).unwrap();
    let w = |i: usize| u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
    assert_eq!(
        [w(0), w(1), w(2), w(3), w(4), w(5)],
        [0x2d, 0x03, 256, 256, 256, 0]
    );
    assert!(b[0x18..].starts_with(b"595.99.02\0"));
    assert!(b[0x118..].starts_with(b"rel/gpu_drv/r595/r597_06-386\0"));
    assert!(b[0x218..].starts_with(b"Private r597_06 rel/gpu_drv/r595/r597_06-386 unknown\0"));
}

#[test]
fn fatal_event_stops_rpcs_and_unload_still_waits_for_halt() {
    use crate::gpu::gsp_static_info_595::*;
    let mut r = booted_rig();
    r.host.gsp.static_reply = Some(vec![0u8; GSP_STATIC_CONFIG_INFO_595_BYTES]);
    r.host.gsp.static_pre_event = Some(event::PMU_HALTED);
    let mut st = R595Rpc::default();
    assert_eq!(
        get_gsp_static_info_r595(
            &mut r.host,
            &mut r.q,
            &mut r.cpu,
            &mut r.elem,
            &mut st,
            100,
            1000,
            &mut GspStaticInfo595::default()
        ),
        Err(NV_ERR_RESET_REQUIRED)
    );
    assert!(st.fatal);
    let before = r.host.gsp.received.len();
    let u = unload_gsp_rm_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut st,
        UNLOAD_POLLS,
    );
    assert_eq!(u.status, Err(NV_ERR_RESET_REQUIRED));
    // No UNLOADING_GUEST_DRIVER went out after the fatal event.
    for _ in 0..10 {
        r.host.delay_us(10);
    }
    assert_eq!(r.host.gsp.received.len(), before);
}

#[test]
fn sync_rpc_result_mapping_follows_issue_rpc_and_wait() {
    assert_eq!(map_rpc_result(0), Ok(()));
    assert_eq!(map_rpc_result(0x1f), Err(NvStatus(0x1f)));
    assert_eq!(map_rpc_result(0xff10_0009), Err(NvStatus(0xff10_0009)));
    assert_eq!(map_rpc_result(0xff00_0007), Err(NV_ERR_GENERIC));
    assert_eq!(map_send_error(NvStatus(0x03)), NV_ERR_GENERIC);
    assert_eq!(map_send_error(NvStatus(0x1f)), NvStatus(0x1f));
}

#[test]
fn large_bidirectional_rpc_round_trips_through_continuation_records() {
    let mut r = booted_rig();
    // 150 000 bytes: three request records (65 456 + 65 456 + 19 088).
    let tx: Vec<u8> = (0..150_000u32).map(|i| (i * 7 + 3) as u8).collect();
    r.host.gsp.echo_function = 0x4c; // GSP_RM_CONTROL
    r.host.gsp.echo_records = 3;
    let mut st = R595Rpc {
        sequence: 5,
        fatal: false,
    };
    let mut rx = vec![0u8; 150_000];
    let n = issue_rpc_and_wait_large_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut st,
        0x4c,
        &tx,
        &mut rx,
        100,
        1000,
    )
    .unwrap();
    assert_eq!(n, tx.len());
    assert_eq!(rx, tx);
    assert_eq!(st.sequence, 8);
    let sent: Vec<_> = r.host.gsp.received[2..].to_vec();
    assert_eq!(
        sent,
        vec![
            (0x4c, 5),
            (func::CONTINUATION_RECORD, 6),
            (func::CONTINUATION_RECORD, 7)
        ]
    );
    // A small call is one record and returns its reply payload.
    r.host.gsp.echo_records = 1;
    let mut rx = [0u8; 16];
    let n = issue_rpc_and_wait_large_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut st,
        0x4c,
        &[9u8; 16],
        &mut rx,
        100,
        1000,
    )
    .unwrap();
    assert_eq!((n, rx, st.sequence), (16, [9u8; 16], 9));
}

#[test]
fn large_reply_into_a_short_buffer_still_consumes_every_continuation() {
    let mut r = booted_rig();
    let tx = vec![0x5au8; 100_000]; // two records each way
    r.host.gsp.echo_function = 0x4c;
    r.host.gsp.echo_records = 2;
    let mut st = R595Rpc::default();
    let mut rx = vec![0u8; 1000];
    let n = issue_rpc_and_wait_large_r595(
        &mut r.host,
        &mut r.q,
        &mut r.cpu,
        &mut r.elem,
        &mut st,
        0x4c,
        &tx,
        &mut rx,
        100,
        1000,
    )
    .unwrap();
    assert_eq!(n, 1000);
    // Nothing of this transaction is left queued: the next receive finds no record.
    assert!(recv_rpc_r595(&mut r.q, &mut r.cpu, &mut r.elem)
        .unwrap()
        .is_none());
}

#[test]
fn large_reply_status_is_the_final_records() {
    // First record reports an error, the final continuation success: success (stock
    // evaluates the last header only). The reverse is an error, VMIOP mapped to generic.
    for (results, want) in [
        (vec![0x1f, 0], Ok(100_000usize)),
        (vec![0, 0x1f], Err(NvStatus(0x1f))),
        (vec![0, 0xff10_0009], Err(NV_ERR_GENERIC)),
    ] {
        let mut r = booted_rig();
        r.host.gsp.echo_function = 0x4c;
        r.host.gsp.echo_records = 2;
        r.host.gsp.echo_results = results;
        let mut st = R595Rpc::default();
        let mut rx = vec![0u8; 100_000];
        let got = issue_rpc_and_wait_large_r595(
            &mut r.host,
            &mut r.q,
            &mut r.cpu,
            &mut r.elem,
            &mut st,
            0x4c,
            &[7u8; 100_000],
            &mut rx,
            100,
            1000,
        );
        assert_eq!(got, want);
    }
}

#[test]
fn fatal_events_before_init_done_are_reported_as_reset_required() {
    let script = vec![
        (event::FORCED_DRIVER_SHUTDOWN, 0, 0),
        (event::PMU_HALTED, 0, 0),
        (event::GSP_INIT_DONE, 0, 0),
    ];
    let mut r = rig(GspFirmwareChipFamily::Tu10x, 5, script);
    let mut b = SimBootstrap::default();
    let done = boot(&mut r, &mut b).unwrap();
    assert_eq!(done.reset_required_events, 2);
    assert_eq!(done.other_events, 0);
}

#[test]
fn received_headers_are_not_rejected_on_version_or_signature() {
    // Stock never checks either field on receive; only the length bounds the payload.
    let mut r = booted_rig();
    let n = r
        .host
        .gsp
        .inject_raw_header_event(event::GSP_LOCKDOWN_NOTICE, 0x0200_0000, 0);
    assert!(n > 0);
    let got = recv_rpc_r595(&mut r.q, &mut r.cpu, &mut r.elem)
        .unwrap()
        .unwrap();
    assert_eq!(got.0.function, event::GSP_LOCKDOWN_NOTICE);
    assert_eq!(got.0.header_version, 0x0200_0000);
    assert_eq!(got.0.signature, 0);
}

#[test]
fn traced_boot_reports_the_failing_step_and_snapshots_the_element() {
    // GSP-RM reports a failed init in INIT_DONE's rpc_result.
    let mut r = rig(
        GspFirmwareChipFamily::Gb20x,
        0,
        vec![(event::GSP_INIT_DONE, 0, 0x55)],
    );
    let mut step = R595Step::Start;
    let res = execute_gsp_boot_r595_traced(
        &mut r.host,
        &mut SimBootstrap::default(),
        RPCS,
        &mut r.q,
        &mut r.cpu,
        &r.layout,
        &mut r.elem,
        POLLS,
        &mut step,
    );
    assert_eq!(res, Err(NvStatus(0x55)));
    assert_eq!(step, R595Step::WaitInitDone);
    let snap = r595_failure_snapshot(&mut r.host, step, NvStatus(0x55), &r.elem, &r.q, true);
    assert_eq!(snap[0], R595Step::WaitInitDone as u32);
    assert_eq!(snap[1], 0x55);
    assert_eq!(snap[12], event::GSP_INIT_DONE); // RPC function
    assert_eq!(snap[13], 0x55); // rpc_result
    assert_eq!(snap[10], crate::gpu::gsp_rpc::RPC_HEADER_VERSION);
    assert_eq!(snap[14], 0, "no queue rejection");
    assert_eq!(snap[19], 1, "one record received");
    assert_eq!(snap[23], event::GSP_INIT_DONE, "newest in history");
}

#[test]
fn unserviced_host_service_requests_survive_a_timeout_in_the_snapshot() {
    let script = vec![
        (event::GSP_LOAD_EXEC_HS_BINARY, 0, 0),
        (event::GSP_LOCKDOWN_NOTICE, 0, 0),
        (event::GSP_LOCKDOWN_NOTICE, 0, 0),
        (event::GSP_LOCKDOWN_NOTICE, 0, 0),
        (event::GSP_LOCKDOWN_NOTICE, 0, 0),
    ];
    let mut r = rig(GspFirmwareChipFamily::Tu10x, 0, script);
    let mut step = R595Step::Start;
    let res = execute_gsp_boot_r595_traced(
        &mut r.host,
        &mut SimBootstrap::default(),
        RPCS,
        &mut r.q,
        &mut r.cpu,
        &r.layout,
        &mut r.elem,
        POLLS,
        &mut step,
    );
    assert_eq!(res, Err(NvStatus(0x65)));
    assert_eq!(step, R595Step::WaitInitDone);
    let snap = r595_failure_snapshot(&mut r.host, step, NvStatus(0x65), &r.elem, &r.q, true);
    assert_eq!(snap[24], 1 << 16 | event::GSP_LOAD_EXEC_HS_BINARY);
    // The request itself has left the 4-deep history.
    assert!(!snap[20..24].contains(&event::GSP_LOAD_EXEC_HS_BINARY));
}

#[test]
fn first_os_error_log_is_kept_for_the_failure_notes() {
    let mut r = rig(GspFirmwareChipFamily::Tu10x, 0, vec![]);
    let mut payload = vec![0u8; 16 + 0x100];
    payload[0..4].copy_from_slice(&79u32.to_le_bytes()); // exceptType (Xid)
    payload[16..16 + 11].copy_from_slice(b"GSP failure");
    let mut elem = Box::new([0u8; ELEMENT_BUF_BYTES]);
    let rpc = RpcHeader::request(event::OS_ERROR_LOG, payload.len() as u32, 0, 0);
    rpc.encode(&mut elem[RPC_OFF..PAYLOAD_OFF]).unwrap();
    elem[PAYLOAD_OFF..PAYLOAD_OFF + payload.len()].copy_from_slice(&payload);
    note_boot_event(&mut r.q, rpc, payload.len(), &elem);
    note_boot_event(&mut r.q, rpc, 0, &elem); // a second one does not overwrite
    let d = r.q.rpc_diag;
    assert_eq!(d[diag::OS_ERROR_COUNT], 2);
    assert_eq!(d[diag::OS_ERROR_EXCEPT], 79);
    let text: Vec<u8> = d[diag::OS_ERROR_TEXT..diag::OS_ERROR_TEXT + 3]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    assert_eq!(&text[..11], b"GSP failure");
}

#[test]
fn os_error_text_stops_at_nul_and_keeps_a_short_tail() {
    let mut r = rig(GspFirmwareChipFamily::Tu10x, 0, vec![]);
    let mut payload = vec![0u8; 16 + 6];
    payload[16..22].copy_from_slice(b"abcde\0");
    payload[21] = 0;
    let mut elem = Box::new([0xeeu8; ELEMENT_BUF_BYTES]);
    let rpc = RpcHeader::request(event::OS_ERROR_LOG, payload.len() as u32, 0, 0);
    elem[PAYLOAD_OFF..PAYLOAD_OFF + payload.len()].copy_from_slice(&payload);
    elem[PAYLOAD_OFF + 16 + 5] = 0xee; // garbage past the payload's end is never read
    note_boot_event(&mut r.q, rpc, payload.len() - 1, &elem);
    let d = r.q.rpc_diag;
    assert_eq!(d[diag::OS_ERROR_TEXT], u32::from_le_bytes(*b"abcd"));
    assert_eq!(d[diag::OS_ERROR_TEXT + 1], u32::from(b'e'));
    assert_eq!(d[diag::OS_ERROR_TEXT + 2], 0);
}

#[test]
fn first_hs_binary_request_parameters_are_kept() {
    let mut r = rig(GspFirmwareChipFamily::Tu10x, 0, vec![]);
    let mut payload = vec![0u8; 80];
    payload[0..8].copy_from_slice(&0x1234_5678_9abc_0000u64.to_le_bytes()); // imemPhysAddr
    payload[32..36].copy_from_slice(&0x100u32.to_le_bytes()); // ucodeImemVA
    payload[64..68].copy_from_slice(&7u32.to_le_bytes()); // ucodeId
    let mut elem = Box::new([0u8; ELEMENT_BUF_BYTES]);
    let rpc = RpcHeader::request(event::GSP_LOAD_EXEC_HS_BINARY, 80, 0, 0);
    elem[PAYLOAD_OFF..PAYLOAD_OFF + 80].copy_from_slice(&payload);
    note_boot_event(&mut r.q, rpc, 80, &elem);
    let mut other = Box::new([0u8; ELEMENT_BUF_BYTES]);
    other[PAYLOAD_OFF] = 0xff; // a second request does not overwrite the first
    note_boot_event(&mut r.q, rpc, 80, &other);
    let d = r.q.rpc_diag;
    assert_eq!(d[diag::LOAD_EXEC], 2 << 16 | event::GSP_LOAD_EXEC_HS_BINARY);
    assert_eq!(d[diag::HS_PARAMS], 0x9abc_0000);
    assert_eq!(d[diag::HS_PARAMS + 1], 0x1234_5678);
    assert_eq!(d[diag::HS_PARAMS + 8], 0x100);
    assert_eq!(d[diag::HS_PARAMS + 16], 7);
}
