# CCL Assignment Codegen Check

This report checks the generated assembly shape before trying more CCL overlap
assignment codegen hints.

## Commands

```bash
cargo rustc -p eidos-mask --release --features x86 -- --emit=asm
cross rustc -p eidos-mask --release --target aarch64-unknown-linux-gnu --features neon -- --emit=asm
```

## Results

| Target | File | Symbol | Instruction-Looking Lines | Calls From Online CCL |
| --- | --- | --- | ---: | ---: |
| x86_64 + x86 feature | `target/release/deps/eidos_mask-0e540f1f9b4ebfe6.s` | `assign_compact_run_label_with_components` | 238 | 1 |
| aarch64 + neon feature | `target/aarch64-unknown-linux-gnu/release/deps/eidos_mask-af20128af6aef3a6.s` | `assign_compact_run_label_with_components` | 208 | 1 |

`assign_compact_run_label_four_with_components` was not emitted as a separately
named symbol in either generated assembly file. That suggests it was inlined,
folded, or otherwise not retained as an out-of-line function.

## Decision

Do not try another blind inline/codegen hint yet.

The prior forced-inline assignment experiment already regressed CM5 CCL from
1.14 ms avg / 1.39 ms P95 / 1.67 ms max to 1.17 ms avg / 1.43 ms P95 /
1.70 ms max. Since the generated assembly already keeps the smaller four-way
specialization out of the symbol table and only calls the generic assignment
from the online CCL body, the next useful work is algorithmic or layout-focused,
not another attribute-only hint.
