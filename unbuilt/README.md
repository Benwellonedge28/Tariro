# unbuilt — source that the compiler never loads

Every `.rs` file in this directory was moved out of `src/` during the
restructure. Nothing here is compiled, type-checked, tested, or linked.

## Why it is here and not in `src/`

`src/` used to hold 3,068 `.rs` files. rustc's own dependency file — the
authoritative list of the sources a compilation actually read — showed that
only 273 of them were part of the build. The other 2,795 were never declared
by any `mod` in a compiled file, so they had not been type-checked since the
crate was written. They were dead weight in the source root: invisible to the
compiler, invisible to the tests, invisible to CI.

They are kept here, in the same tree shape they had under `src/`, so that
wiring one of them into the build later is a `git mv` plus a `mod`
declaration rather than an archaeology project.

## How to tell what is compiled

The crate root (`src/lib.rs`) is the only place a module is declared, so a
file under `src/` that is not reachable from a `pub mod` there is not in the
build. rustc records the authoritative list of the sources it read in its
dependency file, under `target/<profile>/deps/tariro-*.d`.

## When you move one back

1. `git mv unbuilt/<path> src/<path>`
2. Declare it in `src/lib.rs` (or in the `mod.rs` of its parent module).
3. Fix whatever it needed that the last real compilation never checked —
   expect type errors, and expect them to be the reason it was never wired in.
