//! Commodore Amiga 500 memory timing, as seen by its 68000.
//!
//! The 68000 shares chip RAM, the `$C00000` "slow" memory and the custom
//! chips' registers with Fat Agnus's DMA. Memory is shared in 280 ns slots,
//! two of the 68000's 7.16 MHz clocks each. Gary, the bus controller, delays
//! DTACK to bring a cycle into phase with the slots, and withholds it while
//! Agnus has the bus. How long that is depends on the display and the
//! blitter: with six low-resolution or four high-resolution bitplanes, or the
//! blitter running, the CPU can be locked out for a display line or more, and
//! no manual gives a limit. So the timing comes in two configurations:
//!
//! - [`MEMORY_TIMING`]: any display and any DMA. Chip-bus accesses have no
//!   upper bound, so only a routine whose code and data are in fast RAM has
//!   a finite worst case.
//! - [`MEMORY_TIMING_QUIET`]: at most four low-resolution bitplanes, and the
//!   blitter and the Copper not taking slots. Figure 6-9 then gives DMA every
//!   other slot, never two in a row, so an access waits at most one clock to
//!   come into phase and one 2-clock slot: 0 to 3 clocks.
//!
//! Both configurations have Commodore's A590 for fast RAM. Any expansion
//! board can stretch an access by holding XRDY, which Gary passes on, but the
//! A590 makes its own DTACK: none, or one wait state when DMA has upset the
//! 68000's phase against C1 and C3. So its RAM waits 0 or 1 clock whatever
//! the display or blitter is doing. Its SCSI DMA takes the bus between the
//! 68000's bus cycles, which pauses the program rather than stretching an
//! access, and it is not part of this table. Other boards are not covered.
//!
//! The 8520 CIAs sync each access to the 68000's E clock; the MC68000
//! manual's Appendix B gives the bounds, and the copy in `reference/` lacks
//! it, so CIA accesses have no upper bound in either configuration. Nothing
//! in the sources gives the timing of the ROM or the real-time clock, nor of
//! the reserved ranges.
//!
//! Sources, in `reference/by-system/commodore-amiga/` unless noted:
//!
//! - *Amiga Hardware Reference Manual* (1985), pp. 188–192: DMA priorities,
//!   the 68000's share of the slots, and what bitplane and blitter DMA take.
//! - *Amiga Hardware Reference Manual* (1989): the 68000's clock, 7.15909 MHz
//!   (PAL 7.09379), twice the 3.579545 MHz colour clock; Figure 6-9, *DMA Time
//!   Slot Allocation* (p. 190, PDF p. 204); and the memory map, Appendix D
//!   (pp. 293–294).
//! - *A500 Service Manual* (314981-04, October 1990), p. 2-7: Gary syncs the
//!   68000 to C1 and holds DTACK while Fat Agnus has the display buses; p. 2-15,
//!   Gary's block diagram, with XRDY from the expansion board.
//! - *A590 Service Manual* (August 1989), its circuit description: the board
//!   asserts OVR and makes DTACK for its RAM, inserting a single wait state
//!   when the processor's timing is out of step with C1 and C3.
//! - *Commodore Amiga A500/A2000 Technical Reference Manual* (1987): /DTACK,
//!   pin 66, one wait state for a chip-memory cycle that starts out of phase;
//!   `$C00000` memory on the A500 is locked out by the custom chips; the decode
//!   equations (p. 229), which put the 8520s on VPA at `$A00000`–`$BFFFFF`.
//! - Motorola, *MC68000 8-/16-/32-Bit Microprocessors User's Manual*, ninth
//!   edition, in `reference/by-topic/cpu-68000/`: E is ten clocks a period
//!   (§3.7), and a wait state is one clock (§5.1.2).

use crate::{MemoryTiming, Region, WaitStates};

const CHIP_BUS: &str = "HRM (1985) pp. 189-192 and Figure 6-9 (HRM 1989 p. 190); A500 Service Manual p. 2-7: Agnus's DMA can hold off DTACK with no stated limit";
const CHIP_BUS_QUIET: &str = "TRM /DTACK (pin 66): one wait state to come into phase; HRM (1989) Figure 6-9 (p. 190): with up to four low-res planes DMA never takes two slots in a row, and a slot is two clocks";
const A590: &str = "A590 Service Manual, circuit description: the board makes DTACK for its RAM, with one wait state when the 68000 is out of step with C1 and C3";
const AUTOCONFIG: &str = "A500 Service Manual p. 2-15: a board can hold off DTACK with XRDY; HRM (1989) Appendix D: boards appear here before relocation";
const CIA: &str = "TRM decode equations (p. 229): VPA at $A00000-$BFFFFF; MC68000 manual §3.7: synced to E, whose bounds (Appendix B) are not in reference/";
const UNKNOWN: &str = "HRM (1989) Appendix D (pp. 293-294); no source at hand gives its timing";

const fn region(
    start: u32,
    end: u32,
    name: &'static str,
    wait_states: WaitStates,
    source: &'static str,
) -> Region {
    Region {
        start,
        end,
        name,
        wait_states,
        source,
    }
}

/// The A500's map, with the chip-bus and A590 figures supplied.
const fn regions(
    chip: (WaitStates, &'static str),
    expansion: (WaitStates, &'static str),
) -> [Region; 12] {
    let open = WaitStates::AtLeast(0);
    [
        region(0x00_0000, 0x1F_FFFF, "Chip RAM", chip.0, chip.1),
        region(
            0x20_0000,
            0x9F_FFFF,
            "A590 fast RAM",
            expansion.0,
            expansion.1,
        ),
        region(0xA0_0000, 0xBF_FFFF, "8520 CIAs", open, CIA),
        region(
            0xC0_0000,
            0xD7_FFFF,
            "Internal expansion (\"slow\") memory",
            chip.0,
            chip.1,
        ),
        region(0xD8_0000, 0xDB_FFFF, "Reserved", open, UNKNOWN),
        region(0xDC_0000, 0xDC_FFFF, "Real-time clock", open, UNKNOWN),
        region(0xDD_0000, 0xDF_EFFF, "Reserved", open, UNKNOWN),
        region(0xDF_F000, 0xDF_FFFF, "Chip registers", chip.0, chip.1),
        region(0xE0_0000, 0xE7_FFFF, "Reserved", open, UNKNOWN),
        region(0xE8_0000, 0xEF_FFFF, "Auto-config space", open, AUTOCONFIG),
        region(0xF0_0000, 0xFB_FFFF, "Reserved", open, UNKNOWN),
        region(0xFC_0000, 0xFF_FFFF, "System ROM", open, UNKNOWN),
    ]
}

const DEFAULT: [Region; 12] = regions(
    (WaitStates::AtLeast(0), CHIP_BUS),
    (WaitStates::Between(0, 1), A590),
);

const QUIET: [Region; 12] = regions(
    (WaitStates::Between(0, 3), CHIP_BUS_QUIET),
    (WaitStates::Between(0, 1), A590),
);

/// An A500 with an A590, with any display and any DMA.
pub const MEMORY_TIMING: MemoryTiming = MemoryTiming {
    machine: "commodore-amiga",
    configuration: "A500 with an A590, any display or DMA",
    regions: &DEFAULT,
};

/// An A500 with an A590 while the display has at most four low-resolution
/// bitplanes and the blitter and the Copper take no slots.
pub const MEMORY_TIMING_QUIET: MemoryTiming = MemoryTiming {
    machine: "commodore-amiga",
    configuration: "A500 with an A590, quiet bus: at most four low-resolution bitplanes, blitter and Copper idle",
    regions: &QUIET,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Each table covers the 68000's 24-bit address space once, in order.
    #[test]
    fn every_address_is_in_one_region() {
        for timing in [MEMORY_TIMING, MEMORY_TIMING_QUIET] {
            let mut next = 0;
            for r in timing.regions {
                assert_eq!(r.start, next, "{}", r.name);
                assert!(r.end >= r.start, "{}", r.name);
                next = r.end + 1;
            }
            assert_eq!(next, 0x100_0000);
            assert_eq!(timing.region(0x100_0000), None);
        }
    }

    /// Chip RAM, the `$C00000` memory and the custom registers take the
    /// chip-bus figure; the A590's RAM its own; everything else, auto-config
    /// space included, is open-ended in both configurations.
    #[test]
    fn regions_sit_on_the_bus_their_sources_give() {
        let chip = WaitStates::Exactly(7);
        let expansion = WaitStates::Exactly(9);
        for r in regions((chip, "chip"), (expansion, "expansion")) {
            let expected = match r.name {
                "Chip RAM" | "Internal expansion (\"slow\") memory" | "Chip registers" => chip,
                "A590 fast RAM" => expansion,
                _ => WaitStates::AtLeast(0),
            };
            assert_eq!(r.wait_states, expected, "{}", r.name);
        }
    }

    /// The two configurations differ only on the chip bus.
    #[test]
    fn the_quiet_bus_bounds_the_chip_bus() {
        let cases = [
            (0x00_0400, WaitStates::AtLeast(0), WaitStates::Between(0, 3)),
            (0xC0_0000, WaitStates::AtLeast(0), WaitStates::Between(0, 3)),
            (0xDF_F180, WaitStates::AtLeast(0), WaitStates::Between(0, 3)),
            (
                0x20_0000,
                WaitStates::Between(0, 1),
                WaitStates::Between(0, 1),
            ),
            (
                0x9F_FFFE,
                WaitStates::Between(0, 1),
                WaitStates::Between(0, 1),
            ),
            (0xE8_0000, WaitStates::AtLeast(0), WaitStates::AtLeast(0)),
            (0xBF_E001, WaitStates::AtLeast(0), WaitStates::AtLeast(0)),
            (0xF8_0000, WaitStates::AtLeast(0), WaitStates::AtLeast(0)),
            (0xFC_0000, WaitStates::AtLeast(0), WaitStates::AtLeast(0)),
        ];
        for (address, any, quiet) in cases {
            assert_eq!(
                MEMORY_TIMING.wait_states(address),
                Some(any),
                "{address:06X}"
            );
            assert_eq!(
                MEMORY_TIMING_QUIET.wait_states(address),
                Some(quiet),
                "{address:06X}"
            );
        }
        // The CIAs keep both tables open-ended.
        assert_eq!(MEMORY_TIMING.most(), None);
        assert_eq!(MEMORY_TIMING_QUIET.most(), None);
        assert_eq!(MEMORY_TIMING_QUIET.fewest(), 0);
    }
}
