#!/usr/bin/env -S python3 -I
"""Reports how much of the link-order file a plugin build still has (docs/link-order.md).

    python3 -I tools/link-order/coverage.py crates/daedalus-plugin/aarch64.order PLUGIN.so

For each part of the order file (frame path, setup), it prints the share of
entries present in the build, their code size, and how many 64 KB windows
that code spans in the build. Fault-around and readahead make 64 KB the unit
that becomes resident. A build linked in order puts the frame path in a few
windows; a build linked without it spreads the same code over tens. The
script only reports and always exits 0 for a readable input. Regenerate the
order file (gen_order.py) when coverage drops.
"""

import re
import shutil
import subprocess
import sys

HASH = re.compile(r"::h[0-9a-f]{16}$")
WINDOW = 1 << 16


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__.split("\n\n")[1].strip())
    order_path, lib = sys.argv[1:]
    nm = shutil.which("llvm-nm") or "llvm-nm"
    text = subprocess.run([nm, "-S", "--defined-only", "-C", lib], capture_output=True, text=True, check=True).stdout
    syms = {}
    for line in text.splitlines():
        p = line.split(" ", 3)
        if len(p) == 4 and p[2] in "tTwW":
            syms.setdefault(HASH.sub("", p[3]), []).append((int(p[0], 16), int(p[1], 16)))
    parts, current = {}, "frame path"
    for line in open(order_path):
        line = line.strip()
        if line.startswith("#"):
            if line[1:].strip() in ("frame path", "setup"):
                current = line[1:].strip()
            continue
        if line:
            parts.setdefault(current, []).append(line)
    for label, names in parts.items():
        hits = [r for n in names for r in syms.get(n, [])]
        present = sum(1 for n in names if n in syms)
        size = sum(s for _, s in hits)
        windows = {w for a, s in hits for w in range(a // WINDOW, (a + max(s, 1) - 1) // WINDOW + 1)}
        print(f"{label}: {present}/{len(names)} entries ({100.0 * present / max(1, len(names)):.1f} %), "
              f"{size / 1024:.0f} KB, spans {len(windows)} x 64 KB windows "
              f"(in order: {-(-size // WINDOW)})")


if __name__ == "__main__":
    main()
