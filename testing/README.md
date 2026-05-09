# Testing

Keep testing surfaces explicit and documented.

## Default Surface

- `./scripts/check-file-sizes.sh`
- `cargo fmt --check`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`

## Extended Surface

Add Docker, perf, soak, or hardware-specific suites only when they cover real behavior that the default surface cannot.

## Additional Coverage

- File-size linting is warning-only, supports `FILE_SIZE_EXCLUDE_DIRS=path1:path2`, and tracks any current exceptions through `testing/ci/file-size-baseline.txt`
