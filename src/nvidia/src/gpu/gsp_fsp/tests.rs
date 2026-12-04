//! FSP channel against a simulated FSP EMEM device. `tools/oracle_gsp_595.py` runs 595's
//! own `kfspSendMessage` / `kfspReadMessage` against the same device model (FSP_SIM in the
//! oracle) and compares the register traces; keep the two device models in step.
extern crate std;
use super::*;
use crate::gpu::registers::RegisterIo;
use std::vec;
use std::vec::Vec;

/// EMEM channel RM: one 1 KiB window shared by command and message queues.
pub(crate) struct SimFsp {
    emem: [u32; 256],
    ememc: u32,
    qhead: u32,
    qtail: u32,
    mhead: u32,
    mtail: u32,
    /// Bytes of the message being received (MCTP/NVDM headers stripped).
    pub msg: Vec<u8>,
    pub nvdm_type: u8,
    pub packets: u32,
    /// Error code the response reports.
    pub error_code: u32,
    pub trace: Vec<(char, u32, u32)>,
    pub scratch: u32,
    /// NVDM type of every message received, in order.
    pub history: Vec<u8>,
    /// NVDM types answered with error 0xa1 (`INVALID_DATA`) instead of `error_code`.
    pub reject: Vec<u8>,
    /// Post only this many response bytes (a short, malformed response).
    pub truncate_response: Option<usize>,
}

impl SimFsp {
    pub fn new(error_code: u32) -> Self {
        Self {
            emem: [0; 256],
            ememc: 0,
            qhead: 0,
            qtail: 0,
            mhead: 0,
            mtail: 0,
            msg: Vec::new(),
            nvdm_type: 0,
            packets: 0,
            error_code,
            trace: Vec::new(),
            scratch: 0,
            history: Vec::new(),
            reject: Vec::new(),
            truncate_response: None,
        }
    }

    fn off(&self) -> usize {
        (((self.ememc >> 2) & 0x3f) + ((self.ememc >> 8) & 0xff) * 64) as usize
    }

    fn set_off(&mut self, o: usize) {
        let o = o as u32;
        self.ememc = (self.ememc & !0xfffc) | ((o % 64) << 2) | ((o / 64) << 8);
    }

    /// FSP consumes a published command packet; on EOM it posts a command response.
    fn consume(&mut self) {
        let words = (self.qtail / 4 + 1) as usize;
        let mut bytes = Vec::new();
        for w in &self.emem[..words] {
            bytes.extend_from_slice(&w.to_le_bytes());
        }
        let h = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
        let som = h >> 31 & 1 == 1;
        let eom = h >> 30 & 1 == 1;
        let body = if som {
            self.nvdm_type = (u32::from_le_bytes(bytes[4..8].try_into().unwrap()) >> 24) as u8;
            self.history.push(self.nvdm_type);
            self.msg.clear();
            &bytes[8..]
        } else {
            &bytes[4..]
        };
        self.msg.extend_from_slice(body);
        self.packets += 1;
        self.qhead = self.qtail;
        if eom {
            // MCTP header (SOM|EOM) + NVDM header (FSP_RESPONSE) + packed
            // NVDM_PAYLOAD_COMMAND_RESPONSE {taskId, commandNvdmType, errorCode}.
            let mut r = Vec::new();
            r.extend_from_slice(&mctp_header(true, true, 0, 0).to_le_bytes());
            r.extend_from_slice(&nvdm_header(NVDM_TYPE_FSP_RESPONSE).to_le_bytes());
            r.extend_from_slice(&7u32.to_le_bytes());
            r.extend_from_slice(&u32::from(self.nvdm_type).to_le_bytes());
            let err = if self.reject.contains(&self.nvdm_type) {
                0xa1
            } else {
                self.error_code
            };
            r.extend_from_slice(&err.to_le_bytes());
            // 7-byte MCTP header + 1 NVDM-type byte + 12 = 20 bytes payload view; pad to dwords.
            while r.len() % 4 != 0 {
                r.push(0);
            }
            for (i, c) in r.chunks(4).enumerate() {
                self.emem[i] = u32::from_le_bytes(c.try_into().unwrap());
            }
            self.mhead = 0;
            let len = self.truncate_response.unwrap_or(r.len());
            self.mtail = (len - 4) as u32;
        }
    }
}

impl RegisterIo for SimFsp {
    fn read32(&mut self, a: u32) -> Result<u32, NvStatus> {
        let v = match a {
            NV_PFSP_EMEMC_RM => self.ememc,
            NV_PFSP_EMEMD_RM => {
                let o = self.off();
                let v = self.emem[o % 256];
                if self.ememc & EMEMC_AINCR != 0 {
                    self.set_off(o + 1);
                }
                v
            }
            NV_PFSP_QUEUE_HEAD_RM => self.qhead,
            NV_PFSP_QUEUE_TAIL_RM => self.qtail,
            NV_PFSP_MSGQ_HEAD_RM => self.mhead,
            NV_PFSP_MSGQ_TAIL_RM => self.mtail,
            NV_THERM_I2CS_SCRATCH_GB202 => self.scratch,
            NV_PGSP_FALCON_HWCFG2 => 0x1234,
            _ => 0,
        };
        self.trace.push(('R', a, v));
        Ok(v)
    }
    fn write32(&mut self, a: u32, v: u32) -> Result<(), NvStatus> {
        self.trace.push(('W', a, v));
        match a {
            NV_PFSP_EMEMC_RM => self.ememc = v,
            NV_PFSP_EMEMD_RM => {
                let o = self.off();
                self.emem[o % 256] = v;
                if self.ememc & EMEMC_AINCW != 0 {
                    self.set_off(o + 1);
                }
            }
            NV_PFSP_QUEUE_TAIL_RM => self.qtail = v,
            NV_PFSP_QUEUE_HEAD_RM => {
                self.qhead = v;
                if self.qhead != self.qtail {
                    self.consume();
                }
            }
            NV_PFSP_MSGQ_TAIL_RM => self.mtail = v,
            NV_PFSP_MSGQ_HEAD_RM => self.mhead = v,
            _ => {}
        }
        Ok(())
    }
}

impl SequencerHost for SimFsp {
    fn delay_us(&mut self, _us: u32) {}
    fn store_reg(&mut self, _i: u32, _v: u32) -> Result<(), NvStatus> {
        Ok(())
    }
    fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
        Ok(())
    }
}

const POLLS: FspPolls = FspPolls {
    can_send: 10,
    response: 10,
};

/// The COT payload the oracle script sends: deterministic fake hash/key/signature.
pub(crate) fn sample_cot() -> [u8; COT_PAYLOAD_BYTES] {
    let hash: Vec<u8> = (0..48u8).collect();
    let key: Vec<u8> = (0..97u32).map(|i| (i * 3) as u8).collect();
    let sig: Vec<u8> = (0..96u32).map(|i| (i * 5 + 1) as u8).collect();
    let cot = CotPayload {
        version: 2,
        gsp_fmc_sysmem_offset: 0x12_3456_7000,
        frts_sysmem_offset: 0x23_4567_8000,
        frts_sysmem_size: 0x10_0000,
        frts_vidmem_offset: 0x0880_0000,
        frts_vidmem_size: 0x10_0000,
        hash384: &hash,
        public_key: &key,
        signature: &sig,
        gsp_boot_args_sysmem_offset: 0x34_5678_9000,
    };
    let mut out = [0u8; COT_PAYLOAD_BYTES];
    cot.encode(&mut out).unwrap();
    out
}

#[test]
fn headers_match_595_bitfields() {
    assert_eq!(mctp_header(true, true, 0, 0), 0xc000_0000);
    assert_eq!(mctp_header(false, true, 1, 3), 0x7001_0000);
    assert_eq!(nvdm_header(NVDM_TYPE_COT), 0x1410_de7e);
    assert_eq!(nvdm_to_seid(NVDM_TYPE_INFOROM), 1);
    assert_eq!(nvdm_to_seid(NVDM_TYPE_COT), 0);
    assert_eq!(COT_PAYLOAD_BYTES, 860);
}

#[test]
fn cot_is_sent_in_packets_and_acknowledged() {
    let cot = sample_cot();
    let mut fsp = SimFsp::new(0);
    let mut pkt = [0u8; FSP_PACKET_BYTES];
    send_and_read(&mut fsp, &cot, NVDM_TYPE_COT, &mut pkt, POLLS).unwrap();
    assert_eq!(fsp.nvdm_type, NVDM_TYPE_COT);
    assert_eq!(fsp.packets, 1); // 860 + 8 bytes fit one 1 KiB packet
    assert_eq!(&fsp.msg[..COT_PAYLOAD_BYTES], &cot[..]);
    // Response consumed: message queue empty again.
    assert!(!response_available(&mut fsp).unwrap());
}

#[test]
fn large_message_is_split_with_sequence_numbers() {
    let payload: Vec<u8> = (0..2500u32).map(|i| i as u8).collect();
    let mut fsp = SimFsp::new(0);
    let mut pkt = [0u8; FSP_PACKET_BYTES];
    send_and_read(&mut fsp, &payload, NVDM_TYPE_HULK, &mut pkt, POLLS).unwrap();
    // 1016 + 1020 + 464 bytes.
    assert_eq!(fsp.packets, 3);
    assert_eq!(&fsp.msg[..payload.len()], &payload[..]);
}

#[test]
fn fsp_error_codes_map_like_595() {
    for (code, want) in [
        (0x9f, status::OBJECT_NOT_FOUND),
        (0xa1, status::INVALID_DATA),
        (0x1e3, status::INVALID_ARGUMENT),
        (0x55, status::GENERIC),
    ] {
        let mut fsp = SimFsp::new(code);
        let mut pkt = [0u8; FSP_PACKET_BYTES];
        assert_eq!(
            send_and_read(&mut fsp, &[1, 2, 3], NVDM_TYPE_COT, &mut pkt, POLLS),
            Err(want)
        );
    }
}

#[test]
fn busy_channel_times_out_without_writing() {
    let mut fsp = SimFsp::new(0);
    fsp.mtail = 4; // a stale message nobody read
    let mut pkt = [0u8; FSP_PACKET_BYTES];
    assert_eq!(
        send_message(&mut fsp, &[0; 16], NVDM_TYPE_COT, &mut pkt, POLLS),
        Err(status::INSUFFICIENT_RESOURCES)
    );
    assert!(fsp.trace.iter().all(|t| t.0 == 'R'));
}

#[test]
fn secure_boot_and_target_mask() {
    let mut fsp = SimFsp::new(0);
    assert_eq!(wait_secure_boot_gb202(&mut fsp, 3), Err(status::TIMEOUT));
    fsp.scratch = 0xff;
    assert_eq!(wait_secure_boot_gb202(&mut fsp, 3), Ok(()));
    assert!(gsp_target_mask_released(&mut fsp).unwrap());
}

/// Register trace for `tools/oracle_gsp_595.py`; silent unless `NV_RS_ORACLE_DUMP=1`.
#[test]
fn dump_for_oracle() {
    if std::env::var("NV_RS_ORACLE_DUMP").as_deref() != Ok("1") {
        return;
    }
    let mut out = std::string::String::new();
    for (name, payload) in [
        ("cot", sample_cot().to_vec()),
        ("big", (0..2500u32).map(|i| i as u8).collect::<Vec<u8>>()),
    ] {
        let mut fsp = SimFsp::new(0);
        let mut pkt = [0u8; FSP_PACKET_BYTES];
        let t = if name == "cot" {
            NVDM_TYPE_COT
        } else {
            NVDM_TYPE_HULK
        };
        let r = send_and_read(&mut fsp, &payload, t, &mut pkt, POLLS);
        out.clear();
        for (k, a, v) in &fsp.trace {
            out.push_str(&std::format!("{k}{a:x}={v:x};"));
        }
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for b in out.bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x100_0000_01b3);
        }
        std::println!(
            "ORACLE\tfsp_{name}_trace\t{h:016x}:{}:{}",
            fsp.trace.len(),
            r.is_ok()
        );
    }
    let mut cot = [0u8; COT_PAYLOAD_BYTES];
    cot.copy_from_slice(&sample_cot());
    let hex: std::string::String = cot.iter().map(|b| std::format!("{b:02x}")).collect();
    std::println!("ORACLE\tcot_payload\t{hex}");
    let p = GspFmcBootParams {
        regkeys: 0,
        wpr_meta_target: GspDmaTarget::CoherentSystem,
        wpr_meta_size: 256,
        wpr_meta_offset: 0x11_2233_4000,
        libos_args_target: GspDmaTarget::CoherentSystem,
        libos_args_offset: 0x55_6677_8000,
    };
    let mut b = [0u8; GSP_FMC_BOOT_PARAMS_BYTES];
    p.encode(&mut b);
    let hex: std::string::String = b.iter().map(|b| std::format!("{b:02x}")).collect();
    std::println!("ORACLE\tfmc_boot_params\t{hex}");
    let _ = vec![0u8; 1];
}

#[test]
fn frts_layout_for_gb20x() {
    assert_eq!(FRTS_BYTES, 0x10_0000);
    assert_eq!(PMU_RESERVED_SELF_INIT, 0x192_0000);
    assert_eq!(frts_vidmem_offset_gb20x(), 0x1b4_0000);
    let mut fsp = SimFsp::new(0);
    program_frts_sysmem_gb100(&mut fsp, 0x12_3456_7000, FRTS_BYTES).unwrap();
    assert_eq!(
        fsp.trace,
        vec![
            ('W', 0x14f4, 0x3456_7000),
            ('W', 0x14f8, 0x12),
            ('W', 0x14fc, 0x1_0100),
        ]
    );
}

#[test]
fn last_response_fields_expose_what_fsp_acknowledged() {
    let mut fsp = SimFsp::new(0);
    let mut pkt = [0u8; FSP_PACKET_BYTES];
    send_and_read(&mut fsp, &[1, 2, 3], NVDM_TYPE_COT, &mut pkt, POLLS).unwrap();
    assert_eq!(
        last_response_fields(&pkt),
        [
            u32::from(NVDM_TYPE_FSP_RESPONSE),
            7,
            u32::from(NVDM_TYPE_COT),
            0
        ]
    );
    let mut fsp = SimFsp::new(0xa1);
    let _ = send_and_read(&mut fsp, &[1], NVDM_TYPE_COT, &mut pkt, POLLS);
    assert_eq!(last_response_fields(&pkt)[3], 0xa1);
    // An outgoing request left in the buffer is not read as a verdict.
    let mut req = [0u8; FSP_PACKET_BYTES];
    req[MCTP_HEADER_BYTES] = NVDM_TYPE_COT;
    req[MCTP_HEADER_BYTES + 9] = 0x42;
    assert_eq!(
        last_response_fields(&req),
        [u32::from(NVDM_TYPE_COT), u32::MAX, u32::MAX, u32::MAX]
    );
}

#[test]
fn a_short_response_does_not_inherit_the_previous_verdict() {
    let mut fsp = SimFsp::new(0);
    let mut pkt = [0u8; FSP_PACKET_BYTES];
    send_and_read(&mut fsp, &[1], NVDM_TYPE_COT, &mut pkt, POLLS).unwrap();
    assert_eq!(
        last_response_fields(&pkt)[0],
        u32::from(NVDM_TYPE_FSP_RESPONSE)
    );
    // MCTP + NVDM header and 4 payload bytes: taskId only, no errorCode.
    fsp.truncate_response = Some(12);
    assert!(send_and_read(&mut fsp, &[1], NVDM_TYPE_COT, &mut pkt, POLLS).is_err());
    assert_eq!(
        last_response_fields(&pkt),
        [
            u32::from(NVDM_TYPE_UNAVAILABLE),
            u32::MAX,
            u32::MAX,
            u32::MAX
        ]
    );
}
