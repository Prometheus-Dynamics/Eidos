# Zhang-Suen Backend Boundary

`SkeletonizeAlgorithm::ZhangSuenThinning` is a named topology algorithm. The deletion decision is not a generic neighborhood filter: each sub-iteration must read the same pre-deletion mask state, collect marks, and only then delete marked pixels.

## Current Boundary

| Stage | Backend policy | Reason |
| --- | --- | --- |
| Foreground row scan | Shared row helpers may be used | Finding first/last foreground pixels does not decide deletion order. |
| Candidate occupancy | Future x86/bitset helpers may be used | Occupancy can narrow which rows or lanes are worth scalar predicate checks. |
| Neighbor predicate | Scalar reference remains binding | The 8-neighbor count, transition count, and sub-iteration-specific triplet rules define Zhang-Suen behavior. |
| Deletion application | Scalar delayed mark application | Deletes must happen after each full sub-iteration mark pass, not during candidate scanning. |

## Guardrails

- Accelerated helpers may skip empty rows, compute occupancy masks, or identify possible foreground candidates.
- Accelerated helpers must not delete pixels directly or change the two sub-iteration order.
- Any future backend must compare against the local Zhang-Suen oracle fixtures for thin lines, rings, dense blocks, diagonal chains, checkerboards, and noisy masks.
- A faster thinning algorithm must be introduced as a different public algorithm mode, not hidden behind `ZhangSuenThinning`.
