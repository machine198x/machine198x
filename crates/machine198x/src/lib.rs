//! Machine facts that more than one 198x tool reads.
//!
//! Every fact here is authored from a primary source in the umbrella
//! `reference/` library and cites it. Emulator code is something to check
//! against this crate, never a source for it.
//!
//! The first fact is **memory timing**: how many wait states a CPU spends on a
//! memory access, which depends on the address. A CPU datasheet counts clock
//! cycles and memory accesses; the machine decides what each access costs. The
//! Asm198x cycle analyzer combines the two.
//!
//! ```
//! use machine198x::{WaitStates, ti99_4a};
//! // TI-99/4A: a read from VDP data at >8800 goes through the console's
//! // 16-to-8-bit interface; scratchpad RAM at >8300 does not.
//! let timing = ti99_4a::MEMORY_TIMING;
//! assert_eq!(timing.wait_states(0x8800), Some(WaitStates::Exactly(4)));
//! assert_eq!(timing.wait_states(0x8300), Some(WaitStates::Exactly(0)));
//! ```

pub mod amiga500;
pub mod intellivision;
pub mod ti99_4a;

/// Wait states per memory access in one region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WaitStates {
    /// Always this many.
    Exactly(u8),
    /// This many from the machine, plus any a device adds by holding the CPU's
    /// ready line. There is no documented upper bound.
    AtLeast(u8),
    /// From the first to the second, depending on timing the program cannot
    /// see, such as where a bus cycle falls against another chip's clock.
    Between(u8, u8),
}

impl WaitStates {
    /// The fewest wait states an access here can take.
    #[must_use]
    pub const fn min(self) -> u8 {
        match self {
            WaitStates::Exactly(n) | WaitStates::AtLeast(n) | WaitStates::Between(n, _) => n,
        }
    }

    /// The most, or `None` when a device can stretch the access without limit.
    #[must_use]
    pub const fn max(self) -> Option<u8> {
        match self {
            WaitStates::Exactly(n) | WaitStates::Between(_, n) => Some(n),
            WaitStates::AtLeast(_) => None,
        }
    }
}

/// One address range and what an access to it costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Region {
    /// First address, inclusive.
    pub start: u32,
    /// Last address, inclusive.
    pub end: u32,
    /// What lives here, for display.
    pub name: &'static str,
    /// Wait states per memory access.
    pub wait_states: WaitStates,
    /// The primary source for this region's timing, with page.
    pub source: &'static str,
}

impl Region {
    /// Whether `address` falls in this region.
    #[must_use]
    pub const fn contains(&self, address: u32) -> bool {
        self.start <= address && address <= self.end
    }
}

/// A machine's memory regions and their wait states, as seen by one CPU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct MemoryTiming {
    /// The machine, by its slug in the `reference/by-system/` library.
    pub machine: &'static str,
    /// The configuration this table describes.
    pub configuration: &'static str,
    /// Regions in address order, covering the CPU's whole address space once.
    pub regions: &'static [Region],
}

impl MemoryTiming {
    /// The region holding `address`, or `None` outside the address space.
    #[must_use]
    pub fn region(&self, address: u32) -> Option<&'static Region> {
        self.regions.iter().find(|r| r.contains(address))
    }

    /// Wait states for an access to `address`.
    #[must_use]
    pub fn wait_states(&self, address: u32) -> Option<WaitStates> {
        self.region(address).map(|r| r.wait_states)
    }

    /// The fewest wait states any access can take, for the low end of a range
    /// when the addresses are not known.
    #[must_use]
    pub fn fewest(&self) -> u8 {
        self.regions
            .iter()
            .map(|r| r.wait_states.min())
            .min()
            .unwrap_or(0)
    }

    /// The most wait states any access can take, or `None` when some region
    /// has no documented upper bound.
    #[must_use]
    pub fn most(&self) -> Option<u8> {
        self.regions
            .iter()
            .map(|r| r.wait_states.max())
            .try_fold(0, |most, max| max.map(|m| most.max(m)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(start: u32, end: u32, wait_states: WaitStates) -> Region {
        Region {
            start,
            end,
            name: "test",
            wait_states,
            source: "test",
        }
    }

    /// A test map, leaked so it lives as long as a real table.
    fn map(regions: Vec<Region>) -> MemoryTiming {
        MemoryTiming {
            machine: "test",
            configuration: "test",
            regions: Vec::leak(regions),
        }
    }

    #[test]
    fn wait_state_bounds() {
        assert_eq!(WaitStates::Exactly(3).min(), 3);
        assert_eq!(WaitStates::Exactly(3).max(), Some(3));
        assert_eq!(WaitStates::AtLeast(4).min(), 4);
        assert_eq!(WaitStates::AtLeast(4).max(), None);
        assert_eq!(WaitStates::Between(1, 3).min(), 1);
        assert_eq!(WaitStates::Between(1, 3).max(), Some(3));
    }

    /// A machine whose every region is bounded has a finite worst case, and
    /// one open-ended region makes the whole map open-ended.
    #[test]
    fn most_is_bounded_only_when_every_region_is() {
        let bounded = map(vec![
            r(0, 9, WaitStates::Exactly(2)),
            r(10, 19, WaitStates::Exactly(5)),
        ]);
        assert_eq!((bounded.fewest(), bounded.most()), (2, Some(5)));
        let open = map(vec![
            r(0, 9, WaitStates::Exactly(2)),
            r(10, 19, WaitStates::AtLeast(1)),
        ]);
        assert_eq!((open.fewest(), open.most()), (1, None));
        let empty = map(Vec::new());
        assert_eq!(
            (empty.fewest(), empty.most(), empty.region(0)),
            (0, Some(0), None)
        );
    }
}
