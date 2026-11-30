# Machine198x

> Read [`PRINCIPLES.md`](PRINCIPLES.md) first. [`MANIFESTO.md`](MANIFESTO.md) is why the project exists.

Machine facts that more than one 198x tool reads. See
[`../../AGENTS.md`](../../AGENTS.md) for umbrella context and cross-project
rules.

## What this is

The `machine198x` crate. It holds two kinds of machine fact:

- **Memory timing**: wait states per memory region, so a CPU's clock cycles and
  memory accesses become a real figure. The TI-99/4A is the first machine
  (`crates/machine198x/src/ti99_4a.rs`). The Asm198x cycle analyzer reads it.
- **Memory views** (not built yet): how each CPU in a multi-CPU machine sees
  shared memory. On the Mega Drive, Z80 `$0000`–`$1FFF` is 68000
  `$A00000`–`$A01FFF`.

- **Asm198x** reads it to import one CPU's symbols into another CPU's build
  ([asm198x#949](https://github.com/asm198x/asm198x/issues/949)).
- **Emu198x** reads it so a debugger stopped on one CPU can show another CPU's
  symbols ([debug198x#13](https://github.com/debug198x/debug198x/issues/13)).

The binding record is
[`../../decisions/machine-memory-views-get-a-neutral-home.md`](../../decisions/machine-memory-views-get-a-neutral-home.md).

## Status

Building. The crate has memory timing for the TI-99/4A and is not yet on
crates.io: the first publish is manual, before Trusted Publishing can be set
up. Memory views start after Asm198x records which CPU each section runs on
([asm198x#948](https://github.com/asm198x/asm198x/issues/948)), because the
writer ships before the reader.

The family's shared CI, CodeQL, release-plz, release-PR, PR-title, toolchain
and Dependabot workflows are in `.github/`, as
`198x/decisions/project-skeleton-standard.md` describes. The `Protect main`
ruleset should require the checks they run.

## The constraints to protect

- **Authored, not extracted.** Every fact cites `reference/` or `syntheses/`.
  Emulator code is something to check against this crate, never a source for it.
- **Zero dependencies.** Const Rust data, as `mediaspec198x` does it.
- **Grow only on demand.** A new kind of machine fact comes in when a consumer
  needs it.
- **No dependency on `isa198x`.** How a CPU is identified within a machine is
  still open; answer it without depending on another crate.

## Naming

`machine198x`, org-prefixed like every published crate in the family. See
[`../../decisions/crate-naming.md`](../../decisions/crate-naming.md).
