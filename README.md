# machine198x

Machine facts that more than one tool needs, written once and cited.

**Status:** set up, not yet built. There is no crate to depend on yet.

## What it will hold

Some machines have more than one CPU, and each CPU can see the same memory at a
different address. On the Sega Mega Drive, the Z80's RAM at `$0000`–`$1FFF` is
at `$A00000`–`$A01FFF` to the 68000.

`machine198x` will describe, for each machine, which CPUs it has and how each
one sees shared memory. Every fact cites a primary source. The crate will have
no dependencies.

## Who reads it

| | |
|---|---|
| [Asm198x](https://github.com/asm198x/asm198x) | Imports one CPU's labels into another CPU's program. |
| [Emu198x](https://github.com/emu198x/emu198x) | Shows the right symbols in the debugger, whichever CPU is stopped. Its own memory maps are checked against this crate. |

## Licence

GPL-2.0-or-later. See [`LICENSE`](LICENSE).
