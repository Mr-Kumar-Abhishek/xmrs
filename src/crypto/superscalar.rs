//! Pure-Rust RandomX Blake2Generator, SuperscalarHash program generator, and dataset item mixer.

use crate::crypto::blake2b::blake2b_512;

const MAX_SEED_SIZE: usize = 60;
const REGISTER_NEEDS_DISPLACEMENT: usize = 5;
const LOOK_FORWARD_CYCLES: usize = 4;
const MAX_THROWAWAY_COUNT: usize = 256;
pub const SUPERSCALAR_MAX_SIZE: usize = 3 * 256 + 2;

pub struct Blake2Generator {
    data: [u8; 64],
    data_index: usize,
}

impl Blake2Generator {
    pub fn new(seed: &[u8], nonce: u32) -> Self {
        let mut data = [0u8; 64];
        let copy_len = seed.len().min(MAX_SEED_SIZE);
        data[..copy_len].copy_from_slice(&seed[..copy_len]);
        data[MAX_SEED_SIZE..MAX_SEED_SIZE + 4].copy_from_slice(&nonce.to_le_bytes());
        Self {
            data,
            data_index: 64,
        }
    }

    fn check_data(&mut self, bytes_needed: usize) {
        if self.data_index + bytes_needed > 64 {
            self.data = blake2b_512(&self.data);
            self.data_index = 0;
        }
    }

    pub fn get_byte(&mut self) -> u8 {
        self.check_data(1);
        let b = self.data[self.data_index];
        self.data_index += 1;
        b
    }

    pub fn get_u32(&mut self) -> u32 {
        self.check_data(4);
        let v = u32::from_le_bytes(self.data[self.data_index..self.data_index + 4].try_into().unwrap());
        self.data_index += 4;
        v
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SuperscalarOp {
    IsubR = 0,
    IxorR = 1,
    IaddRs = 2,
    ImulR = 3,
    IrorC = 4,
    IaddC7 = 5,
    IxorC7 = 6,
    IaddC8 = 7,
    IxorC8 = 8,
    IaddC9 = 9,
    IxorC9 = 10,
    ImulhR = 11,
    IsmulhR = 12,
    ImulRcp = 13,
}

#[derive(Debug, Clone, Copy)]
pub struct SuperscalarInstr {
    pub op: SuperscalarOp,
    pub dst: u8,
    pub src: u8,
    pub mod_byte: u8,
    pub imm32: u32,
}

pub struct SuperscalarProgram {
    pub instrs: Vec<SuperscalarInstr>,
    pub address_reg: usize,
}

#[inline(always)]
pub fn is_zero_or_power_of_2(x: u64) -> bool {
    (x & x.wrapping_sub(1)) == 0
}

pub fn randomx_reciprocal(divisor: u64) -> u64 {
    debug_assert!(divisor != 0);
    let p2exp63 = 1u64 << 63;
    let mut quotient = p2exp63 / divisor;
    let mut remainder = p2exp63 % divisor;
    let mut bsr = 0u32;
    let mut bit = divisor;
    while bit > 0 {
        bsr += 1;
        bit >>= 1;
    }
    for _ in 0..bsr {
        if remainder >= divisor - remainder {
            quotient = quotient.wrapping_mul(2).wrapping_add(1);
            remainder = remainder.wrapping_mul(2).wrapping_sub(divisor);
        } else {
            quotient = quotient.wrapping_mul(2);
            remainder = remainder.wrapping_mul(2);
        }
    }
    quotient
}

#[inline(always)]
fn sign_extend_i32(x: u32) -> u64 {
    (x as i32 as i64) as u64
}

// Execution ports bitmask: P0=1, P1=2, P5=4
const P0: u8 = 1;
const P1: u8 = 2;
const P5: u8 = 4;
const P01: u8 = P0 | P1;
const P05: u8 = P0 | P5;
const P015: u8 = P0 | P1 | P5;

#[derive(Clone, Copy)]
struct MacroOp {
    latency: usize,
    uop1: u8,
    uop2: u8,
    dependent: bool,
}

const MOP_ADD_RR: MacroOp = MacroOp { latency: 1, uop1: P015, uop2: 0, dependent: false };
const MOP_SUB_RR: MacroOp = MacroOp { latency: 1, uop1: P015, uop2: 0, dependent: false };
const MOP_XOR_RR: MacroOp = MacroOp { latency: 1, uop1: P015, uop2: 0, dependent: false };
const MOP_IMUL_R: MacroOp = MacroOp { latency: 4, uop1: P1, uop2: P5, dependent: false };
const MOP_MUL_R: MacroOp = MacroOp { latency: 4, uop1: P1, uop2: P5, dependent: false };
const MOP_MOV_RR: MacroOp = MacroOp { latency: 0, uop1: 0, uop2: 0, dependent: false };
const MOP_LEA_SIB: MacroOp = MacroOp { latency: 1, uop1: P01, uop2: 0, dependent: false };
const MOP_IMUL_RR: MacroOp = MacroOp { latency: 3, uop1: P1, uop2: 0, dependent: false };
const MOP_IMUL_RR_DEP: MacroOp = MacroOp { latency: 3, uop1: P1, uop2: 0, dependent: true };
const MOP_ROR_RI: MacroOp = MacroOp { latency: 1, uop1: P05, uop2: 0, dependent: false };
const MOP_ADD_RI: MacroOp = MacroOp { latency: 1, uop1: P015, uop2: 0, dependent: false };
const MOP_XOR_RI: MacroOp = MacroOp { latency: 1, uop1: P015, uop2: 0, dependent: false };
const MOP_MOV_RI64: MacroOp = MacroOp { latency: 1, uop1: P015, uop2: 0, dependent: false };

struct SsInfo {
    op: SuperscalarOp,
    ops: &'static [MacroOp],
    result_op: usize,
    dst_op: usize,
    src_op: isize,
}

const INFO_ISUB_R: SsInfo = SsInfo { op: SuperscalarOp::IsubR, ops: &[MOP_SUB_RR], result_op: 0, dst_op: 0, src_op: 0 };
const INFO_IXOR_R: SsInfo = SsInfo { op: SuperscalarOp::IxorR, ops: &[MOP_XOR_RR], result_op: 0, dst_op: 0, src_op: 0 };
const INFO_IADD_RS: SsInfo = SsInfo { op: SuperscalarOp::IaddRs, ops: &[MOP_LEA_SIB], result_op: 0, dst_op: 0, src_op: 0 };
const INFO_IMUL_R: SsInfo = SsInfo { op: SuperscalarOp::ImulR, ops: &[MOP_IMUL_RR], result_op: 0, dst_op: 0, src_op: 0 };
const INFO_IROR_C: SsInfo = SsInfo { op: SuperscalarOp::IrorC, ops: &[MOP_ROR_RI], result_op: 0, dst_op: 0, src_op: -1 };
const INFO_IADD_C7: SsInfo = SsInfo { op: SuperscalarOp::IaddC7, ops: &[MOP_ADD_RI], result_op: 0, dst_op: 0, src_op: -1 };
const INFO_IXOR_C7: SsInfo = SsInfo { op: SuperscalarOp::IxorC7, ops: &[MOP_XOR_RI], result_op: 0, dst_op: 0, src_op: -1 };
const INFO_IADD_C8: SsInfo = SsInfo { op: SuperscalarOp::IaddC8, ops: &[MOP_ADD_RI], result_op: 0, dst_op: 0, src_op: -1 };
const INFO_IXOR_C8: SsInfo = SsInfo { op: SuperscalarOp::IxorC8, ops: &[MOP_XOR_RI], result_op: 0, dst_op: 0, src_op: -1 };
const INFO_IADD_C9: SsInfo = SsInfo { op: SuperscalarOp::IaddC9, ops: &[MOP_ADD_RI], result_op: 0, dst_op: 0, src_op: -1 };
const INFO_IXOR_C9: SsInfo = SsInfo { op: SuperscalarOp::IxorC9, ops: &[MOP_XOR_RI], result_op: 0, dst_op: 0, src_op: -1 };
const INFO_IMULH_R: SsInfo = SsInfo { op: SuperscalarOp::ImulhR, ops: &[MOP_MOV_RR, MOP_MUL_R, MOP_MOV_RR], result_op: 1, dst_op: 0, src_op: 1 };
const INFO_ISMULH_R: SsInfo = SsInfo { op: SuperscalarOp::IsmulhR, ops: &[MOP_MOV_RR, MOP_IMUL_R, MOP_MOV_RR], result_op: 1, dst_op: 0, src_op: 1 };
const INFO_IMUL_RCP: SsInfo = SsInfo { op: SuperscalarOp::ImulRcp, ops: &[MOP_MOV_RI64, MOP_IMUL_RR_DEP], result_op: 1, dst_op: 1, src_op: -1 };

const BUF_484: &[usize] = &[4, 8, 4];
const BUF_7333: &[usize] = &[7, 3, 3, 3];
const BUF_3733: &[usize] = &[3, 7, 3, 3];
const BUF_493: &[usize] = &[4, 9, 3];
const BUF_4444: &[usize] = &[4, 4, 4, 4];
const BUF_3310: &[usize] = &[3, 3, 10];

#[derive(Clone, Copy)]
struct RegisterInfo {
    latency: usize,
    last_op_group: Option<SuperscalarOp>,
    last_op_par: i64,
}

impl Default for RegisterInfo {
    fn default() -> Self {
        Self {
            latency: 0,
            last_op_group: None,
            last_op_par: -1,
        }
    }
}

fn select_register(avail: &[usize], gen: &mut Blake2Generator) -> Option<usize> {
    if avail.is_empty() {
        return None;
    }
    if avail.len() > 1 {
        Some(avail[(gen.get_u32() as usize) % avail.len()])
    } else {
        Some(avail[0])
    }
}

fn schedule_uop(uop: u8, port_busy: &mut [[u8; 3]], start_cycle: usize, max_latency: usize, commit: bool) -> isize {
    for c in start_cycle..(max_latency + 4) {
        if (uop & P5) != 0 && port_busy[c][2] == 0 {
            if commit {
                port_busy[c][2] = uop;
            }
            return c as isize;
        }
        if (uop & P0) != 0 && port_busy[c][0] == 0 {
            if commit {
                port_busy[c][0] = uop;
            }
            return c as isize;
        }
        if (uop & P1) != 0 && port_busy[c][1] == 0 {
            if commit {
                port_busy[c][1] = uop;
            }
            return c as isize;
        }
    }
    -1
}

fn schedule_mop(
    mop: &MacroOp,
    port_busy: &mut [[u8; 3]],
    mut cycle: usize,
    dep_cycle: usize,
    max_latency: usize,
    commit: bool,
) -> isize {
    if mop.dependent && dep_cycle > cycle {
        cycle = dep_cycle;
    }
    if mop.uop1 == 0 {
        return cycle as isize;
    }
    if mop.uop2 == 0 {
        return schedule_uop(mop.uop1, port_busy, cycle, max_latency, commit);
    }
    for c in cycle..(max_latency + 4) {
        let c1 = schedule_uop(mop.uop1, port_busy, c, max_latency, false);
        let c2 = schedule_uop(mop.uop2, port_busy, c, max_latency, false);
        if c1 >= 0 && c1 == c2 {
            if commit {
                schedule_uop(mop.uop1, port_busy, c1 as usize, max_latency, true);
                schedule_uop(mop.uop2, port_busy, c2 as usize, max_latency, true);
            }
            return c1;
        }
    }
    -1
}

struct PendingInstr {
    info: &'static SsInfo,
    src: isize,
    dst: isize,
    mod_byte: u8,
    imm32: u32,
    op_group: SuperscalarOp,
    op_group_par: i64,
    can_reuse: bool,
    group_par_is_source: bool,
}

impl PendingInstr {
    fn create(info: &'static SsInfo, gen: &mut Blake2Generator) -> Self {
        let mut p = Self {
            info,
            src: -1,
            dst: -1,
            mod_byte: 0,
            imm32: 0,
            op_group: info.op,
            op_group_par: -1,
            can_reuse: false,
            group_par_is_source: false,
        };
        match info.op {
            SuperscalarOp::IsubR => {
                p.op_group = SuperscalarOp::IaddRs;
                p.group_par_is_source = true;
            }
            SuperscalarOp::IxorR => {
                p.op_group = SuperscalarOp::IxorR;
                p.group_par_is_source = true;
            }
            SuperscalarOp::IaddRs => {
                p.mod_byte = gen.get_byte();
                p.op_group = SuperscalarOp::IaddRs;
                p.group_par_is_source = true;
            }
            SuperscalarOp::ImulR => {
                p.op_group = SuperscalarOp::ImulR;
                p.group_par_is_source = true;
            }
            SuperscalarOp::IrorC => {
                loop {
                    p.imm32 = (gen.get_byte() & 63) as u32;
                    if p.imm32 != 0 {
                        break;
                    }
                }
            }
            SuperscalarOp::IaddC7 | SuperscalarOp::IaddC8 | SuperscalarOp::IaddC9 => {
                p.imm32 = gen.get_u32();
                p.op_group = SuperscalarOp::IaddC7;
            }
            SuperscalarOp::IxorC7 | SuperscalarOp::IxorC8 | SuperscalarOp::IxorC9 => {
                p.imm32 = gen.get_u32();
                p.op_group = SuperscalarOp::IxorC7;
            }
            SuperscalarOp::ImulhR | SuperscalarOp::IsmulhR => {
                p.can_reuse = true;
                p.op_group_par = gen.get_u32() as i64;
            }
            SuperscalarOp::ImulRcp => {
                loop {
                    p.imm32 = gen.get_u32();
                    if !is_zero_or_power_of_2(p.imm32 as u64) {
                        break;
                    }
                }
            }
        }
        p
    }

    fn create_for_slot(gen: &mut Blake2Generator, slot_size: usize, fetch_type: usize, is_last: bool) -> Self {
        let info = match slot_size {
            3 => {
                if is_last {
                    match gen.get_byte() & 3 {
                        0 => &INFO_ISUB_R,
                        1 => &INFO_IXOR_R,
                        2 => &INFO_IMULH_R,
                        _ => &INFO_ISMULH_R,
                    }
                } else if (gen.get_byte() & 1) == 0 {
                    &INFO_ISUB_R
                } else {
                    &INFO_IXOR_R
                }
            }
            4 => {
                if fetch_type == 4 && !is_last {
                    &INFO_IMUL_R
                } else if (gen.get_byte() & 1) == 0 {
                    &INFO_IROR_C
                } else {
                    &INFO_IADD_RS
                }
            }
            7 => {
                if (gen.get_byte() & 1) == 0 {
                    &INFO_IXOR_C7
                } else {
                    &INFO_IADD_C7
                }
            }
            8 => {
                if (gen.get_byte() & 1) == 0 {
                    &INFO_IXOR_C8
                } else {
                    &INFO_IADD_C8
                }
            }
            9 => {
                if (gen.get_byte() & 1) == 0 {
                    &INFO_IXOR_C9
                } else {
                    &INFO_IADD_C9
                }
            }
            10 => &INFO_IMUL_RCP,
            _ => unreachable!(),
        };
        Self::create(info, gen)
    }

    fn select_source(&mut self, cycle: usize, regs: &[RegisterInfo; 8], gen: &mut Blake2Generator) -> bool {
        let mut avail = Vec::with_capacity(8);
        for (i, r) in regs.iter().enumerate() {
            if r.latency <= cycle {
                avail.push(i);
            }
        }
        if avail.len() == 2 && self.info.op == SuperscalarOp::IaddRs {
            if avail[0] == REGISTER_NEEDS_DISPLACEMENT || avail[1] == REGISTER_NEEDS_DISPLACEMENT {
                self.src = REGISTER_NEEDS_DISPLACEMENT as isize;
                self.op_group_par = REGISTER_NEEDS_DISPLACEMENT as i64;
                return true;
            }
        }
        if let Some(s) = select_register(&avail, gen) {
            self.src = s as isize;
            if self.group_par_is_source {
                self.op_group_par = s as i64;
            }
            true
        } else {
            false
        }
    }

    fn select_destination(
        &mut self,
        cycle: usize,
        allow_chained_mul: bool,
        regs: &[RegisterInfo; 8],
        gen: &mut Blake2Generator,
    ) -> bool {
        let mut avail = Vec::with_capacity(8);
        for (i, r) in regs.iter().enumerate() {
            if r.latency <= cycle
                && (self.can_reuse || (i as isize) != self.src)
                && (allow_chained_mul
                    || self.op_group != SuperscalarOp::ImulR
                    || r.last_op_group != Some(SuperscalarOp::ImulR))
                && (r.last_op_group != Some(self.op_group) || r.last_op_par != self.op_group_par)
                && (self.info.op != SuperscalarOp::IaddRs || i != REGISTER_NEEDS_DISPLACEMENT)
            {
                avail.push(i);
            }
        }
        if let Some(d) = select_register(&avail, gen) {
            self.dst = d as isize;
            true
        } else {
            false
        }
    }
}

pub fn generate_superscalar(gen: &mut Blake2Generator, superscalar_latency: usize) -> SuperscalarProgram {
    let mut port_busy = vec![[0u8; 3]; superscalar_latency + 4];
    let mut regs = [RegisterInfo::default(); 8];
    let mut instrs = Vec::with_capacity(SUPERSCALAR_MAX_SIZE);

    let mut cur: Option<PendingInstr> = None;
    let mut last_op: Option<SuperscalarOp> = None;
    let mut macro_op_idx = 0usize;
    let mut cycle = 0usize;
    let mut dep_cycle = 0usize;
    let mut ports_saturated = false;
    let mut mul_count = 0usize;
    let mut throw_away_count = 0usize;
    let max_prog_size = 3 * superscalar_latency + 2;

    for decode_cycle in 0..superscalar_latency {
        if ports_saturated || instrs.len() >= max_prog_size {
            break;
        }

        let (fetch_type, buf): (usize, &[usize]) = match last_op {
            Some(SuperscalarOp::ImulhR | SuperscalarOp::IsmulhR) => (5, BUF_3310),
            _ if mul_count < decode_cycle + 1 => (4, BUF_4444),
            Some(SuperscalarOp::ImulRcp) => {
                if (gen.get_byte() & 1) != 0 {
                    (0, BUF_484)
                } else {
                    (3, BUF_493)
                }
            }
            _ => match gen.get_byte() & 3 {
                0 => (0, BUF_484),
                1 => (1, BUF_7333),
                2 => (2, BUF_3733),
                _ => (3, BUF_493),
            },
        };

        let mut buf_idx = 0usize;
        while buf_idx < buf.len() {
            let top_cycle = cycle;
            if cur.is_none() || macro_op_idx >= cur.as_ref().unwrap().info.ops.len() {
                if ports_saturated || instrs.len() >= max_prog_size {
                    break;
                }
                cur = Some(PendingInstr::create_for_slot(
                    gen,
                    buf[buf_idx],
                    fetch_type,
                    buf_idx + 1 == buf.len(),
                ));
                macro_op_idx = 0;
            }

            let p = cur.as_mut().unwrap();
            let mop = p.info.ops[macro_op_idx];
            let mut sched = schedule_mop(&mop, &mut port_busy, cycle, dep_cycle, superscalar_latency, false);
            if sched < 0 {
                ports_saturated = true;
                break;
            }

            if macro_op_idx as isize == p.info.src_op {
                let mut forward = 0;
                while forward < LOOK_FORWARD_CYCLES && !p.select_source(sched as usize, &regs, gen) {
                    sched += 1;
                    cycle += 1;
                    forward += 1;
                }
                if forward == LOOK_FORWARD_CYCLES {
                    if throw_away_count < MAX_THROWAWAY_COUNT {
                        throw_away_count += 1;
                        macro_op_idx = p.info.ops.len();
                        continue;
                    }
                    last_op = None;
                    cur = None;
                    break;
                }
            }

            if macro_op_idx == p.info.dst_op {
                let mut forward = 0;
                while forward < LOOK_FORWARD_CYCLES
                    && !p.select_destination(sched as usize, throw_away_count > 0, &regs, gen)
                {
                    sched += 1;
                    cycle += 1;
                    forward += 1;
                }
                if forward == LOOK_FORWARD_CYCLES {
                    if throw_away_count < MAX_THROWAWAY_COUNT {
                        throw_away_count += 1;
                        macro_op_idx = p.info.ops.len();
                        continue;
                    }
                    last_op = None;
                    cur = None;
                    break;
                }
            }

            throw_away_count = 0;
            let sched_commit = schedule_mop(
                &mop,
                &mut port_busy,
                sched as usize,
                sched as usize,
                superscalar_latency,
                true,
            );
            if sched_commit < 0 {
                ports_saturated = true;
                break;
            }

            dep_cycle = (sched_commit as usize) + mop.latency;
            if macro_op_idx == p.info.result_op {
                let dst = p.dst as usize;
                regs[dst].latency = dep_cycle;
                regs[dst].last_op_group = Some(p.op_group);
                regs[dst].last_op_par = p.op_group_par;
            }

            buf_idx += 1;
            macro_op_idx += 1;

            if (sched_commit as usize) >= superscalar_latency {
                ports_saturated = true;
            }
            cycle = top_cycle;

            if macro_op_idx >= p.info.ops.len() {
                let dst = p.dst as u8;
                let src = if p.src >= 0 { p.src as u8 } else { dst };
                let op = p.info.op;
                if matches!(
                    op,
                    SuperscalarOp::ImulR
                        | SuperscalarOp::ImulhR
                        | SuperscalarOp::IsmulhR
                        | SuperscalarOp::ImulRcp
                ) {
                    mul_count += 1;
                }
                last_op = Some(op);
                instrs.push(SuperscalarInstr {
                    op,
                    dst,
                    src,
                    mod_byte: p.mod_byte,
                    imm32: p.imm32,
                });
            }
        }
        cycle += 1;
    }

    let mut asic_lat = [0usize; 8];
    for ins in &instrs {
        let d = ins.dst as usize;
        let s = ins.src as usize;
        let lat_dst = asic_lat[d] + 1;
        let lat_src = if d != s { asic_lat[s] + 1 } else { 0 };
        asic_lat[d] = lat_dst.max(lat_src);
    }
    let mut max_lat = 0usize;
    let mut address_reg = 0usize;
    for (i, &lat) in asic_lat.iter().enumerate() {
        if lat > max_lat {
            max_lat = lat;
            address_reg = i;
        }
    }

    SuperscalarProgram {
        instrs,
        address_reg,
    }
}

pub fn execute_superscalar(r: &mut [u64; 8], prog: &SuperscalarProgram) {
    for ins in &prog.instrs {
        let d = ins.dst as usize;
        let s = ins.src as usize;
        match ins.op {
            SuperscalarOp::IsubR => r[d] = r[d].wrapping_sub(r[s]),
            SuperscalarOp::IxorR => r[d] ^= r[s],
            SuperscalarOp::IaddRs => {
                let shift = (ins.mod_byte >> 2) & 3;
                r[d] = r[d].wrapping_add(r[s] << shift);
            }
            SuperscalarOp::ImulR => r[d] = r[d].wrapping_mul(r[s]),
            SuperscalarOp::IrorC => r[d] = r[d].rotate_right(ins.imm32 & 63),
            SuperscalarOp::IaddC7 | SuperscalarOp::IaddC8 | SuperscalarOp::IaddC9 => {
                r[d] = r[d].wrapping_add(sign_extend_i32(ins.imm32));
            }
            SuperscalarOp::IxorC7 | SuperscalarOp::IxorC8 | SuperscalarOp::IxorC9 => {
                r[d] ^= sign_extend_i32(ins.imm32);
            }
            SuperscalarOp::ImulhR => {
                r[d] = (((r[d] as u128) * (r[s] as u128)) >> 64) as u64;
            }
            SuperscalarOp::IsmulhR => {
                r[d] = (((r[d] as i64 as i128) * (r[s] as i64 as i128)) >> 64) as u64;
            }
            SuperscalarOp::ImulRcp => {
                r[d] = r[d].wrapping_mul(randomx_reciprocal(ins.imm32 as u64));
            }
        }
    }
}

const SUPERSCALAR_MUL0: u64 = 6364136223846793005;
const SUPERSCALAR_ADD1: u64 = 9298411001130361340;
const SUPERSCALAR_ADD2: u64 = 12065312585734608966;
const SUPERSCALAR_ADD3: u64 = 9306329213124626780;
const SUPERSCALAR_ADD4: u64 = 5281919268842080866;
const SUPERSCALAR_ADD5: u64 = 10536153434571861004;
const SUPERSCALAR_ADD6: u64 = 3398623926847679864;
const SUPERSCALAR_ADD7: u64 = 9549104520008361294;

pub fn init_dataset_item(
    cache_mem: &[u8],
    programs: &[SuperscalarProgram],
    item_number: u64,
    argon_memory_kib: usize,
) -> [u64; 8] {
    let cache_line_mask = ((argon_memory_kib * 1024) / 64) - 1;
    let mut rl = [0u64; 8];
    rl[0] = item_number.wrapping_add(1).wrapping_mul(SUPERSCALAR_MUL0);
    rl[1] = rl[0] ^ SUPERSCALAR_ADD1;
    rl[2] = rl[0] ^ SUPERSCALAR_ADD2;
    rl[3] = rl[0] ^ SUPERSCALAR_ADD3;
    rl[4] = rl[0] ^ SUPERSCALAR_ADD4;
    rl[5] = rl[0] ^ SUPERSCALAR_ADD5;
    rl[6] = rl[0] ^ SUPERSCALAR_ADD6;
    rl[7] = rl[0] ^ SUPERSCALAR_ADD7;

    let mut reg_val = item_number;
    for prog in programs {
        let off = ((reg_val as usize) & cache_line_mask) * 64;
        execute_superscalar(&mut rl, prog);
        for q in 0..8 {
            rl[q] ^= u64::from_le_bytes(cache_mem[off + q * 8..off + (q + 1) * 8].try_into().unwrap());
        }
        reg_val = rl[prog.address_reg];
    }
    rl
}
