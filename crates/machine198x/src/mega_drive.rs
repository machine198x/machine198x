//! Sega Mega Drive (Genesis) memory, as seen by its 68000 and its Z80.
//!
//! The Z80 runs its own program from 8 KB of sound RAM at the bottom of its
//! address space. The 68000 puts that program there, and passes it messages,
//! through a window at `$A00000`. It must hold the Z80's bus to use the window;
//! this table gives addresses, not when they may be used.
//!
//! The Z80's `$8000`–`$FFFF` is a window onto 68000 memory, but a register
//! chooses which 32 KB it shows, so no fixed table can translate it.
//!
//! Source: Sega, *Genesis Software Manual* (1989): the Z80 memory map and the
//! 68000's access to it (p. 2), and "Z80 Area" (p. 77).

use crate::{Cpu, MemoryViews, SharedRegion, Window};

/// Any Mega Drive or Genesis, with any cartridge.
pub const MEMORY_VIEWS: MemoryViews = MemoryViews {
    machine: "mega-drive",
    cpus: &[
        Cpu {
            id: "68000",
            role: "Main CPU",
        },
        Cpu {
            id: "z80",
            role: "Sound CPU",
        },
    ],
    shared: &[SharedRegion {
        name: "Sound RAM",
        length: 0x2000,
        windows: &[
            Window {
                cpu: "z80",
                start: 0x0000,
            },
            Window {
                cpu: "68000",
                start: 0xA0_0000,
            },
        ],
        source: "Genesis Software Manual, pp. 2 and 77: sound RAM at Z80 $0000-$1FFF, seen by the 68000 from $A00000 up to $A02000",
    }],
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_ram_translates_both_ways() {
        let views = MEMORY_VIEWS;
        assert_eq!(views.translate("z80", "68000", 0x0000), Some(0xA0_0000));
        assert_eq!(views.translate("z80", "68000", 0x1F00), Some(0xA0_1F00));
        assert_eq!(views.translate("z80", "68000", 0x1FFF), Some(0xA0_1FFF));
        assert_eq!(views.translate("68000", "z80", 0xA0_1F00), Some(0x1F00));
    }

    /// Outside sound RAM there is no fixed answer, so there is none.
    #[test]
    fn nothing_else_translates() {
        let views = MEMORY_VIEWS;
        assert_eq!(views.translate("z80", "68000", 0x2000), None);
        assert_eq!(views.translate("z80", "68000", 0x8000), None);
        assert_eq!(views.translate("68000", "z80", 0x0000), None);
        assert_eq!(views.translate("68000", "z80", 0xA0_2000), None);
    }
}
