//! Machine facts that more than one 198x tool reads.
//!
//! Every fact here is authored from a published primary source and
//! cites it. Emulator code is something to check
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
//!
//! The second is **memory views**: where each CPU in a machine with more than
//! one sees the memory they share.
//!
//! ```
//! use machine198x::mega_drive;
//! // Mega Drive: a byte the Z80 calls $1F00 is $A01F00 to the 68000.
//! let views = mega_drive::MEMORY_VIEWS;
//! assert_eq!(views.translate("z80", "68000", 0x1F00), Some(0xA0_1F00));
//! ```

pub mod amiga500;
pub mod intellivision;
pub mod mega_drive;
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
    /// The machine, by the family's slug for it.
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

/// One of a machine's CPUs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Cpu {
    /// The CPU's name, unique within its machine. It is the processor's own
    /// name in lower case, as `z80`, unless the machine has two the same.
    pub id: &'static str,
    /// What the CPU is for, for display.
    pub role: &'static str,
}

/// Where one CPU sees a region of shared memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Window {
    /// The CPU, by its [`Cpu::id`].
    pub cpu: &'static str,
    /// The region's first address, as this CPU sees it.
    pub start: u32,
}

/// Memory that more than one CPU sees, always at the same places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct SharedRegion {
    /// What lives here, for display.
    pub name: &'static str,
    /// How many bytes it holds.
    pub length: u32,
    /// Where each CPU sees it.
    pub windows: &'static [Window],
    /// The primary source, with page.
    pub source: &'static str,
}

/// How each CPU in a machine sees the memory they share.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct MemoryViews {
    /// The machine, by the family's slug for it.
    pub machine: &'static str,
    /// The machine's CPUs, the one that starts first at the front.
    pub cpus: &'static [Cpu],
    /// The memory they share.
    pub shared: &'static [SharedRegion],
}

impl MemoryViews {
    /// The CPU called `id`.
    #[must_use]
    pub fn cpu(&self, id: &str) -> Option<&'static Cpu> {
        self.cpus.iter().find(|c| c.id == id)
    }

    /// Where the CPU `to` sees the byte that the CPU `from` sees at `address`.
    /// `None` when they do not share it, or the machine has no such CPU.
    #[must_use]
    pub fn translate(&self, from: &str, to: &str, address: u32) -> Option<u32> {
        self.shared.iter().find_map(|region| {
            let start = |cpu| region.windows.iter().find(|w| w.cpu == cpu);
            let offset = address.checked_sub(start(from)?.start)?;
            (offset < region.length).then_some(start(to)?.start + offset)
        })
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

    /// Every window belongs to a CPU the machine has, and each region is
    /// seen by at least two.
    #[test]
    fn memory_views_name_their_own_cpus() {
        for views in [mega_drive::MEMORY_VIEWS] {
            for region in views.shared {
                assert!(region.windows.len() > 1, "{}", region.name);
                for window in region.windows {
                    assert!(views.cpu(window.cpu).is_some(), "{}", window.cpu);
                }
            }
            assert_eq!(views.cpu("6502"), None);
            assert_eq!(views.translate("6502", "68000", 0), None);
        }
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
