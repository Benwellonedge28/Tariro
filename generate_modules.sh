#!/bin/bash
# Audit the module tree of the crate.
#
# After the restructure the crate root is a set of capability clusters, so a
# generator that emits `pub mod` lines no longer describes the tree. What
# matters now is the opposite question: is every file under src/ actually part
# of the build?
#
# rustc's dependency file is the authority: it lists every source file the
# compiler actually read. A file that is not in it is never type-checked,
# never tested, and never linked -- which is exactly where the 2,793 files now
# living in unbuilt/ came from.
#
# Usage: ./generate_modules.sh          # report
#        ./generate_modules.sh --list   # also print the crate-root declarations

set -euo pipefail
cd "$(dirname "$0")"

python3 - <<'PYEOF'
import glob, os, re, sys

SRC = "src"


def newest_dep_info():
    files = glob.glob("target/debug/deps/tariro-*.d")
    if not files:
        return None
    return max(files, key=os.path.getmtime)


dep = newest_dep_info()
if dep is None:
    print("No dep-info found. Run `cargo check --lib` first.")
    sys.exit(1)

compiled = set()
with open(dep, errors="replace") as fh:
    for line in fh:
        for tok in line.replace("\\\n", " ").split():
            tok = tok.strip().rstrip(":")
            if tok.startswith("src/") and tok.endswith(".rs"):
                compiled.add(os.path.normpath(tok))

on_disk = set()
for root, _dirs, files in os.walk(SRC):
    for name in files:
        if name.endswith(".rs"):
            on_disk.add(os.path.normpath(os.path.join(root, name)))

orphans = sorted(on_disk - compiled)

lib = open(os.path.join(SRC, "lib.rs"), errors="replace").read()
declarations = []
for m in re.finditer(r'^pub mod ([a-z0-9_]+);', lib, re.M):
    declarations.append("pub mod %s;" % m.group(1))
for m in re.finditer(r'^pub use crate::([a-z0-9_:]+);', lib, re.M):
    declarations.append("pub use crate::%s;" % m.group(1))

with open("all_modules.txt", "w") as fh:
    fh.write("\n".join(declarations) + "\n")

if "--list" in sys.argv:
    print("crate-root declarations in src/lib.rs:")
    for line in declarations:
        print("  %s" % line)
    print()

print("dep-info used          : %s" % dep)
print("src/*.rs on disk       : %d" % len(on_disk))
print("compiled by rustc      : %d" % len(on_disk & compiled))
print("not in the build       : %d" % len(orphans))
if orphans:
    print()
    for path in orphans[:40]:
        print("  NOT COMPILED %s" % path)
    if len(orphans) > 40:
        print("  ... and %d more" % (len(orphans) - 40))
    print()
    print("These belong in unbuilt/.")
PYEOF
