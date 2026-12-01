#!/usr/bin/env python3
"""Prints the test executables in cargo's `--message-format=json` output (stdin).

    cargo test --no-run --message-format=json ... | scripts/cargo_executables.py [--lib] [--expect N]

Fails loudly instead of printing a short list: exit 1 when cargo's build did
not finish successfully, when no executable was built, or (with --expect)
when the count differs. --lib keeps only library test binaries.
"""
import argparse
import json
import sys


def executables(lines, lib_only):
    found, finished = [], None
    for line in lines:
        try:
            m = json.loads(line)
        except ValueError:
            continue
        if m.get("reason") == "build-finished":
            finished = bool(m.get("success"))
        elif m.get("executable"):
            if lib_only and m.get("target", {}).get("kind") != ["lib"]:
                continue
            found.append(m["executable"])
    return found, finished


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--lib", action="store_true")
    p.add_argument("--expect", type=int)
    a = p.parse_args()
    found, finished = executables(sys.stdin, a.lib)
    if finished is not True:
        sys.exit(f"cargo_executables: cargo build {'failed' if finished is False else 'did not finish'} "
                 f"({len(found)} executables seen)")
    if not found:
        sys.exit("cargo_executables: cargo built no matching executable")
    if a.expect is not None and len(found) != a.expect:
        sys.exit(f"cargo_executables: expected {a.expect} executables, got {len(found)}")
    print("\n".join(found))


if __name__ == "__main__":
    main()
