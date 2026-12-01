//! Mattel Intellivision memory timing, as seen by its CP1610.
//!
//! The CP1610 waits on a slow memory or device only while its BDRDY input is
//! low: it samples BDRDY before each data transfer and waits until it goes
//! high. Both of Mattel's logic boards tie BDRDY to +5 V, and neither
//! cartridge connector carries it, so no memory, device, cartridge or add-on
//! can make an access wait. Every access takes no wait cycles.
//!
//! The STIC also takes the bus, with BUSRQ, to fetch display rows each frame.
//! The CPU grants the bus only between interruptible instructions, so that
//! pauses the program rather than lengthening an access, and it is not part
//! of this table.
//!
//! Sources:
//!
//! - General Instrument, *CP-1600 Microprocessor User's Manual* (May 1975),
//!   in `reference/by-topic/cpu-cp1610/`: BDRDY and BUSRQ.
//! - Mattel Electronics, *Service Manual, Model 2609* (1981), in
//!   `reference/by-system/mattel-intellivision/`: the original Master
//!   Component's logic board schematic, Figure 7-2 (PDF p. 45), with BDRDY
//!   (U1 pin 33) tied to +5 V.
//! - Mattel, *Intellivision II Service Manual* (1982), in the same folder: its
//!   logic board schematic, Figure 8 (PDF p. 27), wired the same way.

use crate::{MemoryTiming, Region, WaitStates};

/// A stock Master Component or Intellivision II, with any cartridge or add-on.
///
/// The CP1610 addresses 16-bit words, so the address space is 64K words.
pub const MEMORY_TIMING: MemoryTiming = MemoryTiming {
    machine: "intellivision",
    configuration: "Master Component (Model 2609) or Intellivision II",
    regions: &[Region {
        start: 0x0000,
        end: 0xFFFF,
        name: "All memory and devices",
        wait_states: WaitStates::Exactly(0),
        source: "Model 2609 service manual, Figure 7-2 (PDF p. 45), and Intellivision II service manual, Figure 8 (PDF p. 27): BDRDY tied to +5 V",
    }],
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Every address the CP1610 can reach costs nothing extra, so the
    /// machine's figures are the CPU's own.
    #[test]
    fn no_access_waits() {
        for address in 0..=0xFFFF {
            assert_eq!(
                MEMORY_TIMING.wait_states(address),
                Some(WaitStates::Exactly(0)),
                "{address:04X}"
            );
        }
        assert_eq!(MEMORY_TIMING.region(0x1_0000), None);
        assert_eq!((MEMORY_TIMING.fewest(), MEMORY_TIMING.most()), (0, Some(0)));
    }
}
