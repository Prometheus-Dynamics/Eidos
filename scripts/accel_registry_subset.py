#!/usr/bin/env python3
"""Writes the kernels of one crate that carry an asm `symbol` from the accel
registry dump, and prints how many.

    scripts/accel_registry_subset.py REGISTRY.json OUT.json CRATE

Zero kernels for a crate is a valid answer (prints 0). A registry that does
not parse or has no kernels at all is an error (exit 1), never an empty subset.
"""
import json
import sys


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    registry, out, crate = sys.argv[1:]
    with open(registry) as f:
        d = json.load(f)
    kernels = d.get("kernels")
    if not kernels:
        sys.exit(f"accel_registry_subset: {registry} has no kernels")
    prefix = crate.replace("-", "_") + "::"
    d["kernels"] = [k for k in kernels if k.get("symbol") and k["test"].startswith(prefix)]
    with open(out, "w") as f:
        json.dump(d, f)
    print(len(d["kernels"]))


if __name__ == "__main__":
    main()
