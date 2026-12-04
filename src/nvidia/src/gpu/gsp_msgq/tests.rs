//! Scripted CPU <-> GSP exchange over one shared block. `tools/oracle_gsp_595.py`
//! replays the identical script through 595's `msgq.c` (see its MSGQ_PROBE) and
//! compares the chained digest; keep the two in step.
extern crate std;
use super::*;
use crate::gpu::gsp_queues::{
    SharedQueueLayout, QUEUE_ELEMENT_ALIGN_LOG2, QUEUE_HEADER_ALIGN_LOG2,
};
use std::boxed::Box;
use std::vec;
use std::vec::Vec;

const SIZE: u32 = 0x4_0000;

impl QueueMem for Vec<u8> {
    fn len(&self) -> usize {
        self.as_slice().len()
    }
    fn rd32(&mut self, off: usize) -> Option<u32> {
        self.as_mut_slice().rd32(off)
    }
    fn wr32(&mut self, off: usize, v: u32) -> Option<()> {
        self.as_mut_slice().wr32(off, v)
    }
    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {
        self.as_mut_slice().read(off, dst)
    }
    fn write(&mut self, off: usize, src: &[u8]) -> Option<()> {
        self.as_mut_slice().write(off, src)
    }
}

fn fnv1a(h: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *h ^= u64::from(b);
        *h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
}

/// RPC header (`rpc_message_header_v03_00`) + payload, written at `elem[0x30..]`.
fn build_rpc(
    elem: &mut [u8; ELEMENT_BUF_BYTES],
    function: u32,
    seq: u32,
    payload_len: usize,
    fill: u8,
) {
    elem.fill(0);
    let r = QUEUE_ELEMENT_HDR_SIZE as usize;
    let words = [
        0x0300_0000u32,
        0x4350_5256,
        0x20 + payload_len as u32,
        function,
        0,
        0,
        seq,
        0,
    ];
    for (i, w) in words.iter().enumerate() {
        elem[r + 4 * i..r + 4 * i + 4].copy_from_slice(&w.to_le_bytes());
    }
    for j in 0..payload_len {
        elem[r + 0x20 + j] = fill.wrapping_add(j as u8);
    }
}

struct World {
    mem: Vec<u8>,
    cpu: GspRpcQueue,
    gsp: GspRpcQueue,
    chain: u64,
    steps: u32,
    received: u64,
}

impl World {
    fn new() -> Self {
        Self::with_flags(MSGQ_FLAGS_SWAP_RX, MSGQ_FLAGS_SWAP_RX)
    }

    /// `cpu_flags` / `gsp_flags`: the `msgqTxCreate` flags each endpoint publishes.
    fn with_flags(cpu_flags: u32, gsp_flags: u32) -> Self {
        let l = SharedQueueLayout::silicon_default();
        let (cq, sq) = (l.cmdq_offset() as usize, l.statq_offset() as usize);
        let mut w = World {
            mem: vec![0u8; l.total_bytes() as usize],
            cpu: GspRpcQueue::new(),
            gsp: GspRpcQueue::new(),
            chain: 0xcbf2_9ce4_8422_2325,
            steps: 0,
            received: 0xcbf2_9ce4_8422_2325,
        };
        // Boot order: CPU creates the command queue, GSP-RM creates its status queue and
        // links to the command queue, then the CPU links to the status queue.
        let (h, e) = (QUEUE_HEADER_ALIGN_LOG2, QUEUE_ELEMENT_ALIGN_LOG2);
        w.cpu
            .msgq
            .tx_create(&mut w.mem, cq, SIZE, 0x1000, h, e, cpu_flags)
            .unwrap();
        w.step();
        w.gsp
            .msgq
            .tx_create(&mut w.mem, sq, SIZE, 0x1000, h, e, gsp_flags)
            .unwrap();
        w.step();
        w.gsp.msgq.rx_link(&mut w.mem, cq, SIZE, 0x1000).unwrap();
        w.step();
        w.cpu.msgq.rx_link(&mut w.mem, sq, SIZE, 0x1000).unwrap();
        w.step();
        w
    }

    fn step(&mut self) {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        fnv1a(&mut h, &self.mem);
        fnv1a(&mut self.chain, &h.to_le_bytes());
        self.steps += 1;
    }

    /// Drains `side`'s receive queue; for GSP, replies to each message.
    fn drain(
        &mut self,
        gsp_side: bool,
        elem: &mut [u8; ELEMENT_BUF_BYTES],
        reply: &mut [u8; ELEMENT_BUF_BYTES],
    ) -> u32 {
        let mut n = 0;
        loop {
            let q = if gsp_side {
                &mut self.gsp
            } else {
                &mut self.cpu
            };
            let got = q.receive(&mut self.mem, elem).unwrap();
            let Some(len) = got else { break };
            // A queue never holds more than 62 messages: anything beyond is a broken ring.
            assert!(n < 64, "drain did not terminate");
            fnv1a(&mut self.received, &elem[..len]);
            self.step();
            n += 1;
            if gsp_side {
                let rpc_len = u32::from_le_bytes(elem[0x38..0x3c].try_into().unwrap()) as usize;
                let seq = u32::from_le_bytes(elem[0x48..0x4c].try_into().unwrap());
                build_rpc(reply, 0x2000, seq, (rpc_len * 7) % 3000, 0x5a);
                self.gsp.send(&mut self.mem, reply).unwrap();
                self.step();
                if seq % 5 == 4 {
                    // A stale duplicate (previous element sequence): the CPU side must
                    // consume and skip it (`GspMsgQueueReceiveStatus` retry path).
                    let saved = self.gsp.tx_seq;
                    self.gsp.tx_seq = saved - 1;
                    self.gsp.send(&mut self.mem, reply).unwrap();
                    self.gsp.tx_seq = saved;
                    self.step();
                }
            }
        }
        n
    }
}

/// Runs the script; returns (chained digest, steps, received digest, cpu msgs sent,
/// times the command queue was full).
pub(super) fn run_script() -> (u64, u32, u64, u32, u32) {
    run_script_flags(MSGQ_FLAGS_SWAP_RX, MSGQ_FLAGS_SWAP_RX)
}

pub(super) fn run_script_flags(cpu_flags: u32, gsp_flags: u32) -> (u64, u32, u64, u32, u32) {
    let mut w = World::with_flags(cpu_flags, gsp_flags);
    let mut elem: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
    let mut tmp: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
    let mut reply: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
    let mut rng = Rng(0x1234_5678);
    let mut sent = 0;
    let mut busy = 0;
    for k in 0..120u32 {
        let len = (rng.next() % (3 * 4096 + 500)) as usize;
        build_rpc(&mut elem, 0x1000 + k % 50, k, len, k as u8);
        for attempt in 0.. {
            assert!(attempt < 4, "message {k} never fit in the command queue");
            match w.cpu.send(&mut w.mem, &mut elem) {
                Ok(_) => break,
                Err(s) if s == status::BUSY_RETRY => {
                    busy += 1;
                    // Queue full: GSP-RM catches up, then the CPU collects replies.
                    w.drain(true, &mut tmp, &mut reply);
                    w.drain(false, &mut tmp, &mut reply);
                }
                Err(s) => panic!("send {k}: {s:?}"),
            }
        }
        sent += 1;
        w.step();
        // Early on GSP keeps up; later it lags 40 sends, so the command queue fills and
        // the BUSY path runs.
        if (k < 60 && k % 3 == 2) || (k >= 60 && k % 40 == 39) {
            w.drain(true, &mut tmp, &mut reply);
            w.drain(false, &mut tmp, &mut reply);
        }
    }
    w.drain(true, &mut tmp, &mut reply);
    w.drain(false, &mut tmp, &mut reply);
    (w.chain, w.steps, w.received, sent, busy)
}

#[test]
fn every_message_arrives_in_order_through_wraparound() {
    let mut w = World::new();
    let mut elem: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
    let mut got: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
    // 63 entries per queue; 3-element messages wrap the ring many times.
    for k in 0..200u32 {
        build_rpc(&mut elem, 0x1000, k, 2 * 4096 + 100, k as u8);
        assert_eq!(w.cpu.send(&mut w.mem, &mut elem), Ok(3));
        let len = w.gsp.receive(&mut w.mem, &mut got).unwrap().unwrap();
        assert_eq!(len, 0x30 + 0x20 + 2 * 4096 + 100);
        assert_eq!(&got[0x30..len], &elem[0x30..len]);
        assert_eq!(u32::from_le_bytes(got[0x24..0x28].try_into().unwrap()), k);
    }
    assert_eq!(w.gsp.receive(&mut w.mem, &mut got), Ok(None));
}

#[test]
fn full_queue_reports_busy_without_writing() {
    let mut w = World::new();
    let mut elem: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
    build_rpc(&mut elem, 0x1000, 0, 4 * 4096, 1); // 5 elements
    for _ in 0..12 {
        assert_eq!(w.cpu.send(&mut w.mem, &mut elem), Ok(5)); // 60 of 62 usable
    }
    let l = SharedQueueLayout::silicon_default();
    let wp = |m: &[u8]| {
        let o = l.cmdq_offset() as usize + 16;
        u32::from_le_bytes(m[o..o + 4].try_into().unwrap())
    };
    let before = wp(&w.mem);
    assert_eq!(w.cpu.send(&mut w.mem, &mut elem), Err(status::BUSY_RETRY));
    assert_eq!(wp(&w.mem), before, "nothing submitted");
    assert_eq!(w.cpu.tx_seq, 12, "sequence not consumed");
}

#[test]
fn corrupted_element_is_rejected_and_consumed() {
    let mut w = World::new();
    let mut elem: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
    let mut got: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
    build_rpc(&mut elem, 0x1000, 0, 64, 1);
    w.cpu.send(&mut w.mem, &mut elem).unwrap();
    let l = SharedQueueLayout::silicon_default();
    let first_entry = l.cmdq_offset() as usize + 0x1000;
    w.mem[first_entry + 0x60] ^= 0xff;
    assert_eq!(
        w.gsp.receive(&mut w.mem, &mut got),
        Err(status::INVALID_DATA)
    );
    assert_eq!(w.gsp.receive(&mut w.mem, &mut got), Ok(None));
}

#[test]
fn script_runs() {
    let (_, steps, _, sent, busy) = run_script();
    assert_eq!(sent, 120);
    assert!(busy > 0, "the script must exercise the full-queue path");
    assert!(steps > 240);
}

/// Digest for `tools/oracle_gsp_595.py`; silent unless `NV_RS_ORACLE_DUMP=1`.
#[test]
fn dump_for_oracle() {
    if std::env::var("NV_RS_ORACLE_DUMP").as_deref() != Ok("1") {
        return;
    }
    // Every combination of the two endpoints' SWAP_RX flags (595 swaps only when both set
    // it); the unsuffixed keys are the both-swap case the boot uses.
    for (cf, gf) in [(1, 1), (0, 0), (1, 0), (0, 1)] {
        let (chain, steps, received, sent, _) = run_script_flags(cf, gf);
        let sfx = if (cf, gf) == (1, 1) {
            std::string::String::new()
        } else {
            std::format!("_{cf}{gf}")
        };
        std::println!("ORACLE\tmsgq_chain{sfx}\t{chain:016x}");
        std::println!("ORACLE\tmsgq_steps{sfx}\t{steps}");
        std::println!("ORACLE\tmsgq_received{sfx}\t{received:016x}");
        std::println!("ORACLE\tmsgq_sent{sfx}\t{sent}");
    }
}

#[test]
fn element_count_must_match_rpc_length() {
    let mut w = World::new();
    let mut elem: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
    let mut got: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
    build_rpc(&mut elem, 0x1000, 0, 5000, 7); // 0x30 + 0x20 + 5000 bytes = 2 elements
    w.cpu.send(&mut w.mem, &mut elem).unwrap();
    let l = SharedQueueLayout::silicon_default();
    let first = l.cmdq_offset() as usize + 0x1000;
    // Claim 1 element; fix the checksum so only the count is wrong.
    let fix = |m: &mut Vec<u8>, count: u32| {
        m[first + 0x28..first + 0x2c].copy_from_slice(&count.to_le_bytes());
    };
    for bad in [0u32, 1] {
        fix(&mut w.mem, bad);
        let before_seq = w.gsp.rx_seq;
        assert_eq!(
            w.gsp.receive(&mut w.mem, &mut got),
            Err(status::INVALID_DATA)
        );
        assert_eq!(w.gsp.rx_seq, before_seq, "nothing consumed for count {bad}");
    }
    // More slots than published: a record in flight, nothing read or consumed.
    fix(&mut w.mem, 3);
    let before_seq = w.gsp.rx_seq;
    assert_eq!(w.gsp.receive(&mut w.mem, &mut got), Ok(None));
    assert_eq!(w.gsp.rx_seq, before_seq);
    fix(&mut w.mem, 2);
    assert!(w.gsp.receive(&mut w.mem, &mut got).unwrap().is_some());
}

#[test]
fn padded_element_count_is_accepted_like_stock() {
    // A peer that advertises 2 slots for an RPC that fits in 1 (stock trusts elemCount and
    // checksums the logical length): both slots are consumed, the record is received.
    let mut w = World::new();
    let mut elem: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
    let mut got: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
    build_rpc(&mut elem, 0x1000, 0, 5000, 7); // 2 slots
    w.cpu.send(&mut w.mem, &mut elem).unwrap();
    let l = SharedQueueLayout::silicon_default();
    let first = l.cmdq_offset() as usize + 0x1000;
    // Shrink the RPC to 64 payload bytes (1 slot needed) and re-checksum the logical
    // record; elemCount stays 2.
    let r = QUEUE_ELEMENT_HDR_SIZE as usize;
    let rpc_len = 0x20u32 + 64;
    w.mem[first + r + 8..first + r + 12].copy_from_slice(&rpc_len.to_le_bytes());
    w.mem[first + 0x20..first + 0x24].copy_from_slice(&0u32.to_le_bytes());
    let len = r + rpc_len as usize;
    let sum = checksum32(&w.mem[first..first + 0x2000], len);
    w.mem[first + 0x20..first + 0x24].copy_from_slice(&sum.to_le_bytes());
    let n = w.gsp.receive(&mut w.mem, &mut got).unwrap().unwrap();
    assert_eq!(n, len);
    assert_eq!(w.gsp.rx_seq, 1);
    assert_eq!(
        w.gsp.receive(&mut w.mem, &mut got),
        Ok(None),
        "both slots consumed"
    );
}

#[test]
fn status_queue_header_with_bad_read_pointer_is_rejected_and_retriable() {
    let l = SharedQueueLayout::silicon_default();
    let (cq, sq) = (l.cmdq_offset() as usize, l.statq_offset() as usize);
    let mut mem = vec![0u8; l.total_bytes() as usize];
    let (h, e) = (QUEUE_HEADER_ALIGN_LOG2, QUEUE_ELEMENT_ALIGN_LOG2);
    let mut cpu = GspRpcQueue::new();
    let mut gsp = GspRpcQueue::new();
    cpu.msgq
        .tx_create(&mut mem, cq, SIZE, 0x1000, h, e, MSGQ_FLAGS_SWAP_RX)
        .unwrap();
    gsp.msgq
        .tx_create(&mut mem, sq, SIZE, 0x1000, h, e, MSGQ_FLAGS_SWAP_RX)
        .unwrap();
    // rxHdrOff (header word 6) pointing at the first entry, and misaligned.
    for bad in [0x1000u32, 0x22] {
        mem[sq + 24..sq + 28].copy_from_slice(&bad.to_le_bytes());
        assert_eq!(cpu.msgq.rx_link(&mut mem, sq, SIZE, 0x1000), Err(-10));
    }
    mem[sq + 24..sq + 28].copy_from_slice(&0x20u32.to_le_bytes());
    assert_eq!(cpu.msgq.rx_link(&mut mem, sq, SIZE, 0x1000), Ok(()));
}

#[test]
fn rejections_record_their_reason_and_receipts_their_function() {
    let mut w = World::new();
    let mut elem: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
    let mut got: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
    build_rpc(&mut elem, 0x1000, 0, 5000, 7);
    w.cpu.send(&mut w.mem, &mut elem).unwrap();
    let l = SharedQueueLayout::silicon_default();
    let first = l.cmdq_offset() as usize + 0x1000;
    w.mem[first + 0x28..first + 0x2c].copy_from_slice(&1u32.to_le_bytes());
    assert_eq!(
        w.gsp.receive(&mut w.mem, &mut got),
        Err(status::INVALID_DATA)
    );
    assert_eq!(w.gsp.last_rx_reject >> 24, rx_reject::COUNT);
    assert_eq!((w.gsp.last_rx_reject >> 16) & 0xff, 1);
    w.mem[first + 0x28..first + 0x2c].copy_from_slice(&2u32.to_le_bytes());
    assert!(w.gsp.receive(&mut w.mem, &mut got).unwrap().is_some());
    assert_eq!(w.gsp.rx_records, 1);
    assert_eq!(w.gsp.rx_history[0], 0x1000);
}
