//! Texas Instruments TI-99/4A memory timing, as seen by its TMS9900.
//!
//! The TMS9900 makes 16-bit accesses. Only the console ROM and the 256-byte
//! scratchpad RAM sit on its 16-bit bus. Everything else is reached through
//! the console's 16-to-8-bit interface, which makes two 8-bit accesses and
//! holds the CPU's READY line low until both are done: 4 wait states. A slow
//! device can hold READY low for longer.
//!
//! Sources, in `reference/by-system/ti-99-4a/`:
//!
//! - TI, *Home Computer Servicing Manual* (October 1983): memory selection
//!   logic (PDF p. 43), READY generation (PDF p. 49), GROM READY (PDF p. 59),
//!   and the TMS9919 sound chip's READY (PDF p. 85).
//! - TI, *TI-99/4A Console and Peripheral Expansion System Technical Data*
//!   (1983): I/O connector READY (printed p. 8), memory map and memory-mapped
//!   devices (printed p. 9), and Figure B, *I/O Read Timing* (printed p. 13),
//!   which labels clock cycles 2 to 5 of a multiplexed access as wait states.
//! - TI, *TMS9918A/TMS9928A/TMS9929A Video Display Processors Data Manual*
//!   (November 1982), in `reference/by-topic/vdp-tms9918/`: the VDP's CPU
//!   interface has no READY output, and leaves its 2–8 µs VRAM access time to
//!   software.
//! - TI drawings 1039330 rev B (the PHP1260 Memory Expansion Card, 1982) and
//!   1041336 (the sidecar RAM Expansion, Product 156, 1981): each wires READY
//!   only to a 74LS00 input in its refresh logic, so neither 32K expansion
//!   holds READY, and expansion RAM costs exactly the interface's 4.
//!
//! Devices in `>8000`–`>9FFF` are only partly decoded, so each answers across
//! its whole 1K block (Technical Data, printed p. 9). The regions follow those
//! blocks.

use crate::{MemoryTiming, Region, WaitStates};

const EXPANSION: &str = "Technical Data, Figure B (printed p. 13); TI drawings 1039330 sheet 2 and 1041336 sheets 1-2 (READY is an input only)";

const SELECT: &str =
    "Servicing Manual, memory selection logic and READY generation (PDF pp. 43, 49)";
const INTERFACE: &str =
    "Technical Data, Figure B (printed p. 13); I/O connector READY, pin 12 (printed p. 8)";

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

/// A stock TI-99/4A console, with or without the Peripheral Expansion System,
/// and with TI's own 32K memory expansion when one is fitted.
///
/// Console modifications change this table. A common one adds 16-bit RAM on
/// the CPU's own bus, which takes no wait states.
pub const MEMORY_TIMING: MemoryTiming = MemoryTiming {
    machine: "ti-99-4a",
    configuration: "stock console",
    regions: &[
        region(
            0x0000,
            0x1FFF,
            "Console ROM",
            WaitStates::Exactly(0),
            SELECT,
        ),
        region(
            0x2000,
            0x3FFF,
            "Memory expansion (low)",
            WaitStates::Exactly(4),
            EXPANSION,
        ),
        region(
            0x4000,
            0x5FFF,
            "Peripheral device service routine ROM",
            WaitStates::AtLeast(4),
            INTERFACE,
        ),
        region(
            0x6000,
            0x7FFF,
            "Cartridge ROM/RAM",
            WaitStates::AtLeast(4),
            INTERFACE,
        ),
        region(
            0x8000,
            0x83FF,
            "Scratchpad RAM",
            WaitStates::Exactly(0),
            SELECT,
        ),
        region(
            0x8400,
            0x87FF,
            "Sound (TMS9919)",
            WaitStates::AtLeast(4),
            "Technical Data, Figure B (printed p. 13); Servicing Manual, TMS9919 READY (PDF p. 85)",
        ),
        region(
            0x8800,
            0x8FFF,
            "VDP (TMS9918A)",
            WaitStates::Exactly(4),
            "Technical Data, Figure B (printed p. 13); TMS9918A data manual, CPU interface (no READY)",
        ),
        region(0x9000, 0x97FF, "Speech", WaitStates::AtLeast(4), INTERFACE),
        region(
            0x9800,
            0x9FFF,
            "GROM",
            WaitStates::AtLeast(4),
            "Technical Data, Figure B (printed p. 13); Servicing Manual, GROM READY (PDF p. 59)",
        ),
        region(
            0xA000,
            0xFFFF,
            "Memory expansion (high)",
            WaitStates::Exactly(4),
            EXPANSION,
        ),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The regions cover the TMS9900's 64 KB once, in order, with no gaps.
    #[test]
    fn regions_tile_the_address_space() {
        let regions = MEMORY_TIMING.regions;
        assert_eq!(regions.first().map(|r| r.start), Some(0));
        assert_eq!(regions.last().map(|r| r.end), Some(0xFFFF));
        for pair in regions.windows(2) {
            assert!(pair[0].start <= pair[0].end, "{}", pair[0].name);
            assert_eq!(
                pair[0].end + 1,
                pair[1].start,
                "{} -> {}",
                pair[0].name,
                pair[1].name
            );
        }
        for address in 0..=0xFFFF {
            let holding = regions.iter().filter(|r| r.contains(address)).count();
            assert_eq!(holding, 1, "{address:04X}");
        }
        assert_eq!(MEMORY_TIMING.region(0x1_0000), None);
    }

    /// Regions start on the console's address decode: 8K blocks from the
    /// 74LS138 (Servicing Manual, PDF p. 43), and 1K device blocks within
    /// `>8000`–`>9FFF` (Technical Data, printed p. 9).
    #[test]
    fn regions_follow_the_address_decode() {
        for r in MEMORY_TIMING.regions {
            let block = if (0x8000..=0x9FFF).contains(&r.start) {
                0x400
            } else {
                0x2000
            };
            assert_eq!(r.start % block, 0, "{}", r.name);
            assert_eq!((r.end + 1) % block, 0, "{}", r.name);
        }
    }

    /// Only the two selects that keep the interface's START signal inactive
    /// avoid it; everything else costs at least Figure B's 4 wait states.
    #[test]
    fn only_rom_and_scratchpad_bypass_the_interface() {
        let fast: Vec<&str> = MEMORY_TIMING
            .regions
            .iter()
            .filter(|r| r.wait_states.min() == 0)
            .map(|r| r.name)
            .collect();
        assert_eq!(fast, ["Console ROM", "Scratchpad RAM"]);
        for r in MEMORY_TIMING.regions {
            assert!(
                r.wait_states == WaitStates::Exactly(0) || r.wait_states.min() == 4,
                "{}",
                r.name
            );
            assert!(!r.source.is_empty(), "{}", r.name);
        }
        assert_eq!(MEMORY_TIMING.fewest(), 0);
        assert_eq!(MEMORY_TIMING.most(), None);
    }

    /// Partial decoding: every address in a device's 1K block answers as that
    /// device, so the VDP write port at `>8C02` costs the same as `>8800`.
    #[test]
    fn mirrors_cost_the_same() {
        assert_eq!(
            MEMORY_TIMING.wait_states(0x8C02),
            Some(WaitStates::Exactly(4))
        );
        assert_eq!(
            MEMORY_TIMING.wait_states(0x8000),
            MEMORY_TIMING.wait_states(0x8300)
        );
        assert_eq!(
            MEMORY_TIMING.wait_states(0x9802),
            Some(WaitStates::AtLeast(4))
        );
    }

    /// TI's 32K expansions read READY but never drive it (drawings 1039330
    /// and 1041336), so both halves of expansion RAM cost exactly 4, while
    /// devices that do hold READY stay open-ended.
    #[test]
    fn expansion_ram_is_bounded_and_slow_devices_are_not() {
        for address in [0x2000, 0x3FFF, 0xA000, 0xFFFF] {
            assert_eq!(
                MEMORY_TIMING.wait_states(address),
                Some(WaitStates::Exactly(4)),
                "{address:04X}"
            );
        }
        for address in [0x8400, 0x9000, 0x9800] {
            assert_eq!(
                MEMORY_TIMING.wait_states(address),
                Some(WaitStates::AtLeast(4)),
                "{address:04X}"
            );
        }
    }

    /// The TMS9900 data manual's `C + W·M`, applied to an instruction whose
    /// memory accesses all land in one region: `MOV R1,R2` is 14 cycles and 4
    /// accesses, so 14 with code and workspace in scratchpad, and 30 in
    /// expansion RAM.
    #[test]
    fn one_region_cost_example() {
        let cost = |address| {
            14 + u32::from(
                MEMORY_TIMING
                    .wait_states(address)
                    .map_or(0, WaitStates::min),
            ) * 4
        };
        assert_eq!(cost(0x8300), 14);
        assert_eq!(cost(0xA000), 30);
    }
}
