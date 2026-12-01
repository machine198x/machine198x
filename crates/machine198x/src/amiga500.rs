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
//!   upper bound.
//! - [`MEMORY_TIMING_QUIET`]: at most four low-resolution bitplanes, and the
//!   blitter and the Copper not taking slots. Figure 6-9 then gives DMA every
//!   other slot, never two in a row, so an access waits at most one clock to
//!   come into phase and one 2-clock slot: 0 to 3 clocks.
//!
//! Expansion boards can stretch any access by holding XRDY, which Gary
//! passes on, so expansion memory has no upper bound unless the quiet
//! configuration's assumption that no board does so holds. The 8520 CIAs sync
//! each access to the 68000's E clock; the MC68000 manual's Appendix B gives
//! the bounds, and the copy in `reference/` lacks it, so CIA accesses have no
//! upper bound in either configuration. Nothing in the sources gives the
//! timing of the ROM or the real-time clock, nor of the reserved ranges.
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
const EXPANSION: &str =
    "A500 Service Manual p. 2-15: Gary passes the board's XRDY, which can hold off DTACK";
const EXPANSION_QUIET: &str = "A500 Service Manual p. 2-15: DTACK is Gary's own unless the board holds XRDY, which this configuration assumes no board does";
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

/// The A500's map, with the chip bus and expansion figures supplied.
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
            "Expansion memory (auto-config)",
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
        region(
            0xE8_0000,
            0xEF_FFFF,
            "Auto-config space",
            expansion.0,
            expansion.1,
        ),
        region(0xF0_0000, 0xFB_FFFF, "Reserved", open, UNKNOWN),
        region(0xFC_0000, 0xFF_FFFF, "System ROM", open, UNKNOWN),
    ]
}

const DEFAULT: [Region; 12] = regions(
    (WaitStates::AtLeast(0), CHIP_BUS),
    (WaitStates::AtLeast(0), EXPANSION),
);

const QUIET: [Region; 12] = regions(
    (WaitStates::Between(0, 3), CHIP_BUS_QUIET),
    (WaitStates::Exactly(0), EXPANSION_QUIET),
);

/// A stock A500, with any display and any DMA, and any expansion.
pub const MEMORY_TIMING: MemoryTiming = MemoryTiming {
    machine: "commodore-amiga",
    configuration: "A500, any display or DMA",
    regions: &DEFAULT,
};

/// A stock A500 while the display has at most four low-resolution bitplanes,
/// the blitter and the Copper take no slots, and no expansion board holds
/// XRDY.
pub const MEMORY_TIMING_QUIET: MemoryTiming = MemoryTiming {
    machine: "commodore-amiga",
    configuration: "A500, quiet bus: at most four low-resolution bitplanes, blitter and Copper idle, no board holding XRDY",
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
    /// chip-bus figure; expansion memory and auto-config space the expansion
    /// figure; everything else is open-ended in both configurations.
    #[test]
    fn regions_sit_on_the_bus_their_sources_give() {
        let chip = WaitStates::Exactly(7);
        let expansion = WaitStates::Exactly(9);
        for r in regions((chip, "chip"), (expansion, "expansion")) {
            let expected = match r.name {
                "Chip RAM" | "Internal expansion (\"slow\") memory" | "Chip registers" => chip,
                "Expansion memory (auto-config)" | "Auto-config space" => expansion,
                _ => WaitStates::AtLeast(0),
            };
            assert_eq!(r.wait_states, expected, "{}", r.name);
        }
    }

    /// The two configurations differ only on the chip bus and expansion.
    #[test]
    fn the_quiet_bus_bounds_the_chip_bus_and_expansion() {
        let cases = [
            (0x00_0400, WaitStates::AtLeast(0), WaitStates::Between(0, 3)),
            (0xC0_0000, WaitStates::AtLeast(0), WaitStates::Between(0, 3)),
            (0xDF_F180, WaitStates::AtLeast(0), WaitStates::Between(0, 3)),
            (0x20_0000, WaitStates::AtLeast(0), WaitStates::Exactly(0)),
            (0xE8_0000, WaitStates::AtLeast(0), WaitStates::Exactly(0)),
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
