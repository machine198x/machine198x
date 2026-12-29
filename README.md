# machine198x

Machine facts that more than one tool needs, written once and cited.

**Status:** building. Published to crates.io as `machine198x`.

## What it holds

**Memory timing.** A CPU datasheet counts clock cycles and memory accesses,
but what each access costs depends on the machine. On the TI-99/4A, console
ROM and scratchpad RAM take no wait states, expansion RAM and the VDP take 4
through the console's 16-to-8-bit interface, and sound, speech, GROM and
cartridges take at least 4, since those devices can stretch an access. `machine198x::ti99_4a` records
each region, citing TI's own manuals. On the Intellivision, Mattel ties the
CPU's wait line high, so no access waits; `machine198x::intellivision` records
that from both of Mattel's logic board schematics.

On the Amiga 500, the 68000 shares chip RAM and the custom registers with the
display and the blitter, which can lock it out with no documented limit.
`machine198x::amiga500` gives two tables: any display and DMA, where those
accesses have no upper bound, and a quiet bus (at most four low-resolution
bitplanes, blitter and Copper idle), where each waits 0 to 3 clocks, from the
Hardware Reference Manual's slot allocation and the A500's own manuals. Both
assume Commodore's A590 for fast RAM, which waits 0 or 1 clock whatever DMA
is doing.

**Memory views.** Some machines have more than one CPU, and each CPU can see the same memory at a
different address. On the Sega Mega Drive, the Z80's RAM at `$0000`–`$1FFF` is
at `$A00000`–`$A01FFF` to the 68000. `machine198x::mega_drive` translates
between the two, from Sega's *Genesis Software Manual*. Memory that a program
can move, such as the Z80's window onto the cartridge, isn't in the table.

Every fact cites a primary source, and the crate has no dependencies.

## Who reads it

| | |
|---|---|
| [Asm198x](https://github.com/asm198x/asm198x) | Counts real cycles with each machine's wait states. Imports one CPU's labels into another CPU's program. |
| [Emu198x](https://github.com/emu198x/emu198x) | Shows the right symbols in the debugger, whichever CPU is stopped. Its own memory maps are checked against this crate. |

## Licence

GPL-2.0-or-later. See [`LICENSE`](LICENSE).
