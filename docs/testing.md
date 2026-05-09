# Testing

This template splits validation into a default workspace loop and any optional extended suites you add later.

## Default Surface

- `cargo fmt --check`
- `./scripts/check-file-sizes.sh`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo doc --workspace --no-deps`

## Extended Surface

Add Docker, perf, soak, hardware, or feature-matrix suites only when they validate behavior the default surface cannot cover.

## Additional Coverage

- File-size linting is warning-only, supports `FILE_SIZE_EXCLUDE_DIRS=path1:path2`, and tracks current exceptions through `testing/ci/file-size-baseline.txt`
