#!/usr/bin/env python3
"""Percentiles of a bench run, for anything published from raw board files.

    python3 -I scripts/run_percentiles.py [--key frame_ms] [--column tick_ms] RUN...

RUN is a replay's JSON (a list of frame times under --key) or a tick CSV (a
column of --column, the flush tick and other non-live rows left to the caller).

The percentile interpolates between the samples at (n - 1) * q, as numpy does
by default. The benches' own percentiles take the nearest sample to that same
position. Don't read a sorted list at int(q * n): it is one rank high, and on
600 frames that moved a p99 by 2.6 ms.
"""

import argparse
import csv
import json


def percentile(values, q):
    ordered = sorted(values)
    position = (len(ordered) - 1) * q
    low = int(position)
    high = min(low + 1, len(ordered) - 1)
    return ordered[low] + (ordered[high] - ordered[low]) * (position - low)


def load(path, key, column):
    if path.endswith(".csv"):
        with open(path, newline="") as rows:
            return [float(row[column]) for row in csv.DictReader(rows)]
    with open(path) as run:
        return [float(value) for value in json.load(run)[key]]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--key", default="frame_ms")
    parser.add_argument("--column", default="tick_ms")
    parser.add_argument("runs", nargs="+")
    args = parser.parse_args()
    for path in args.runs:
        values = load(path, args.key, args.column)
        print(
            f"{path} n {len(values)}"
            f" p50 {percentile(values, 0.5):.2f}"
            f" p90 {percentile(values, 0.9):.2f}"
            f" p99 {percentile(values, 0.99):.2f}"
            f" max {max(values):.2f}"
            f" mean {sum(values) / len(values):.2f}"
        )


if __name__ == "__main__":
    main()
