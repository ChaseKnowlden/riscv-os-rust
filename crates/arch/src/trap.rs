//! Supervisor-mode trap state for RV64.

use core::mem::{align_of, size_of};

/// Register state saved when entering a supervisor-mode trap.
///
/// General-purpose registers are stored in architectural register-number
/// order, omitting `x0` because it is hard-wired to zero. The trailing CSRs
/// describe the interrupted context and the reason for the trap.
///
/// This layout is part of the assembly interface. Keep its order stable and
/// use the exported offsets in trap entry and return code.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C, align(16))]
pub struct TrapFrame {
    /// x1
    pub ra: u64,
    /// x2, the interrupted stack pointer.
    pub sp: u64,
    /// x3
    pub gp: u64,
    /// x4
    pub tp: u64,
    /// x5
    pub t0: u64,
    /// x6
    pub t1: u64,
    /// x7
    pub t2: u64,
    /// x8
    pub s0: u64,
    /// x9
    pub s1: u64,
    /// x10
    pub a0: u64,
    /// x11
    pub a1: u64,
    /// x12
    pub a2: u64,
    /// x13
    pub a3: u64,
    /// x14
    pub a4: u64,
    /// x15
    pub a5: u64,
    /// x16
    pub a6: u64,
    /// x17
    pub a7: u64,
    /// x18
    pub s2: u64,
    /// x19
    pub s3: u64,
    /// x20
    pub s4: u64,
    /// x21
    pub s5: u64,
    /// x22
    pub s6: u64,
    /// x23
    pub s7: u64,
    /// x24
    pub s8: u64,
    /// x25
    pub s9: u64,
    /// x26
    pub s10: u64,
    /// x27
    pub s11: u64,
    /// x28
    pub t3: u64,
    /// x29
    pub t4: u64,
    /// x30
    pub t5: u64,
    /// x31
    pub t6: u64,
    /// Supervisor status at the time of the trap.
    pub sstatus: u64,
    /// Address at which execution resumes after `sret`.
    pub sepc: u64,
    /// Encoded trap cause.
    pub scause: u64,
    /// Trap-specific auxiliary value, such as a faulting address.
    pub stval: u64,
}

/// Byte offsets used by trap entry and return assembly.
pub mod offset {
    use super::TrapFrame;

    pub const RA: usize = core::mem::offset_of!(TrapFrame, ra);
    pub const SP: usize = core::mem::offset_of!(TrapFrame, sp);
    pub const GP: usize = core::mem::offset_of!(TrapFrame, gp);
    pub const TP: usize = core::mem::offset_of!(TrapFrame, tp);
    pub const T0: usize = core::mem::offset_of!(TrapFrame, t0);
    pub const T1: usize = core::mem::offset_of!(TrapFrame, t1);
    pub const T2: usize = core::mem::offset_of!(TrapFrame, t2);
    pub const S0: usize = core::mem::offset_of!(TrapFrame, s0);
    pub const S1: usize = core::mem::offset_of!(TrapFrame, s1);
    pub const A0: usize = core::mem::offset_of!(TrapFrame, a0);
    pub const A1: usize = core::mem::offset_of!(TrapFrame, a1);
    pub const A2: usize = core::mem::offset_of!(TrapFrame, a2);
    pub const A3: usize = core::mem::offset_of!(TrapFrame, a3);
    pub const A4: usize = core::mem::offset_of!(TrapFrame, a4);
    pub const A5: usize = core::mem::offset_of!(TrapFrame, a5);
    pub const A6: usize = core::mem::offset_of!(TrapFrame, a6);
    pub const A7: usize = core::mem::offset_of!(TrapFrame, a7);
    pub const S2: usize = core::mem::offset_of!(TrapFrame, s2);
    pub const S3: usize = core::mem::offset_of!(TrapFrame, s3);
    pub const S4: usize = core::mem::offset_of!(TrapFrame, s4);
    pub const S5: usize = core::mem::offset_of!(TrapFrame, s5);
    pub const S6: usize = core::mem::offset_of!(TrapFrame, s6);
    pub const S7: usize = core::mem::offset_of!(TrapFrame, s7);
    pub const S8: usize = core::mem::offset_of!(TrapFrame, s8);
    pub const S9: usize = core::mem::offset_of!(TrapFrame, s9);
    pub const S10: usize = core::mem::offset_of!(TrapFrame, s10);
    pub const S11: usize = core::mem::offset_of!(TrapFrame, s11);
    pub const T3: usize = core::mem::offset_of!(TrapFrame, t3);
    pub const T4: usize = core::mem::offset_of!(TrapFrame, t4);
    pub const T5: usize = core::mem::offset_of!(TrapFrame, t5);
    pub const T6: usize = core::mem::offset_of!(TrapFrame, t6);
    pub const SSTATUS: usize = core::mem::offset_of!(TrapFrame, sstatus);
    pub const SEPC: usize = core::mem::offset_of!(TrapFrame, sepc);
    pub const SCAUSE: usize = core::mem::offset_of!(TrapFrame, scause);
    pub const STVAL: usize = core::mem::offset_of!(TrapFrame, stval);
}

/// Size reserved on the supervisor stack for a trap frame.
pub const FRAME_SIZE: usize = size_of::<TrapFrame>();

/// Required stack alignment for a trap frame.
pub const FRAME_ALIGN: usize = align_of::<TrapFrame>();

const _: () = assert!(FRAME_SIZE == 288);
const _: () = assert!(FRAME_ALIGN == 16);

#[cfg(test)]
mod tests {
    use core::mem::{align_of, size_of};

    use super::{FRAME_ALIGN, FRAME_SIZE, TrapFrame, offset};

    #[test]
    fn layout_matches_the_rv64_assembly_contract() {
        let offsets = [
            offset::RA,
            offset::SP,
            offset::GP,
            offset::TP,
            offset::T0,
            offset::T1,
            offset::T2,
            offset::S0,
            offset::S1,
            offset::A0,
            offset::A1,
            offset::A2,
            offset::A3,
            offset::A4,
            offset::A5,
            offset::A6,
            offset::A7,
            offset::S2,
            offset::S3,
            offset::S4,
            offset::S5,
            offset::S6,
            offset::S7,
            offset::S8,
            offset::S9,
            offset::S10,
            offset::S11,
            offset::T3,
            offset::T4,
            offset::T5,
            offset::T6,
            offset::SSTATUS,
            offset::SEPC,
            offset::SCAUSE,
            offset::STVAL,
        ];

        for (slot, actual) in offsets.into_iter().enumerate() {
            assert_eq!(actual, slot * size_of::<u64>());
        }
        assert_eq!(size_of::<TrapFrame>(), FRAME_SIZE);
        assert_eq!(FRAME_SIZE, 288);
        assert_eq!(align_of::<TrapFrame>(), FRAME_ALIGN);
        assert_eq!(FRAME_ALIGN, 16);
    }
}
