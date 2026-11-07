#!/usr/bin/env -S python3 -I
"""Linker wrapper that links the Eidos plugin in its hot-path order (docs/link-order.md).

Use it as cargo's linker for the target (`linker = ".../link.py"`). It runs
the real driver (`EIDOS_LINK_ORDER_CC`, default `cc`) with the same
arguments. A link gets the order when all of these hold:

- it makes a shared object whose file name contains `EIDOS_LINK_ORDER_MATCH`
  (default `eidos`);
- `EIDOS_LINK_ORDER` names an order file;
- it runs on lld (`-fuse-ld=lld` in the arguments or in `EIDOS_LINK_ORDER_CC`).

The wrapper then passes lld a `--symbol-ordering-file`: the order file
resolved against the link's own objects, each demangled name becoming this
build's mangled symbols.

Missing pieces only cost locality: another linker gets no order option, a
name that is not in the build is skipped (lld runs with
`--no-warn-symbol-ordering`), and a missing or failing nm links without an
order, with a warning. The order never changes what is linked, only where
the functions land.

    python3 -I tools/link-order/link.py --self-test
"""

import os
import re
import shutil
import subprocess
import sys

HASH = re.compile(r"::h[0-9a-f]{16}$")


def warn(msg):
    print(f"link-order: {msg}", file=sys.stderr)


def read_order(path):
    with open(path) as f:
        return [l.strip() for l in f if l.strip() and not l.lstrip().startswith("#")]


def symbol_lines(text):
    """(type, name) of each symbol line of `nm` output, headers and blanks skipped."""
    out = []
    for line in text.splitlines():
        parts = line.split(None, 2)
        if len(parts) == 3 and len(parts[1]) == 1:
            out.append((parts[1], parts[2]))
        elif len(parts) == 2 and len(parts[0]) == 1:
            out.append((parts[0], parts[1]))
    return out


def resolve(order, raw, demangled):
    """Mangled names for `order`, from the aligned raw and demangled nm lines.

    Names that are not in the build are dropped. Returns (mangled, found).
    """
    by_name = {}
    for (kind, mangled), (_, name) in zip(raw, demangled):
        if kind in "tTwW":
            by_name.setdefault(HASH.sub("", name), []).append(mangled)
    out, seen, found = [], set(), 0
    for name in order:
        hits = by_name.get(name)
        if not hits:
            continue
        found += 1
        for m in hits:
            if m not in seen:
                seen.add(m)
                out.append(m)
    return out, found


def expand(args):
    """Arguments with rustc's `@file` response files read in."""
    out = []
    for a in args:
        if a.startswith("@") and os.path.isfile(a[1:]):
            with open(a[1:]) as f:
                out += [l.rstrip("\n").replace("\\ ", " ") for l in f if l.strip()]
        else:
            out.append(a)
    return out


def find_nm():
    for tool in (os.environ.get("EIDOS_LINK_ORDER_NM"), "llvm-nm"):
        if tool and shutil.which(tool):
            return tool
    return None


def order_args(args):
    """Extra linker arguments for this link, or [] to link as it is."""
    order = os.environ.get("EIDOS_LINK_ORDER")
    if not order:
        return []
    flat = expand(args)
    out = next((flat[i + 1] for i, a in enumerate(flat[:-1]) if a == "-o"), "")
    match = os.environ.get("EIDOS_LINK_ORDER_MATCH", "eidos")
    if "-shared" not in flat or match not in os.path.basename(out):
        return []
    cc = os.environ.get("EIDOS_LINK_ORDER_CC", "cc")
    if not any(a == "-fuse-ld=lld" or a.endswith("-fuse-ld=lld") for a in flat + cc.split()):
        warn("the link is not on lld (-fuse-ld=lld); linking without an order")
        return []
    if not os.path.isfile(order):
        warn(f"no order file {order}; linking without an order")
        return []
    nm = find_nm()
    if nm is None:
        warn("llvm-nm not found (EIDOS_LINK_ORDER_NM); linking without an order")
        return []
    inputs = [a for a in flat if a.endswith((".o", ".rlib", ".a")) and os.path.isfile(a)]
    try:
        raw = subprocess.run([nm, "-p", "--defined-only", *inputs], capture_output=True, text=True, check=True).stdout
        dem = subprocess.run([nm, "-p", "--defined-only", "-C", *inputs], capture_output=True, text=True, check=True).stdout
    except (OSError, subprocess.CalledProcessError) as e:
        warn(f"nm failed ({e}); linking without an order")
        return []
    names = read_order(order)
    mangled, found = resolve(names, symbol_lines(raw), symbol_lines(dem))
    resolved = out + ".link-order"
    with open(resolved, "w") as f:
        f.writelines(m + "\n" for m in mangled)
    pct = 100.0 * found / max(1, len(names))
    warn(f"{found} of {len(names)} entries ({pct:.0f} %) in this build, {len(mangled)} symbols ordered")
    return [f"-Wl,--symbol-ordering-file={resolved}", "-Wl,--no-warn-symbol-ordering"]


def self_test():
    raw = symbol_lines("x.o:\n0000 t _RNvCsAAA_5eidos3hot\n0010 T _RNvCsAAA_5eidos4cold\n0020 d _RNvCsAAA_5eidos4data\n")
    dem = symbol_lines("x.o:\n0000 t eidos::hot\n0010 T eidos::cold\n0020 d eidos::data\n")
    order = ["eidos::hot", "eidos::gone_since_the_trace", "eidos::data", "eidos::cold"]
    mangled, found = resolve(order, raw, dem)
    assert mangled == ["_RNvCsAAA_5eidos3hot", "_RNvCsAAA_5eidos4cold"], mangled
    assert found == 2, found
    legacy = symbol_lines("0 t _ZN5eidos3hot17h0123456789abcdefE\n")
    assert resolve(["eidos::hot"], legacy, symbol_lines("0 t eidos::hot::h0123456789abcdef\n"))[1] == 1
    print("link-order self-test: ok")


def main():
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return
    args = sys.argv[1:]
    cc = os.environ.get("EIDOS_LINK_ORDER_CC", "cc").split()
    try:
        extra = order_args(args)
    except Exception as e:  # never break a link over its order
        warn(f"skipped ({e!r})")
        extra = []
    os.execvp(cc[0], cc + args + extra)


if __name__ == "__main__":
    main()
