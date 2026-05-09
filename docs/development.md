# Development

This workspace follows the shared Rust layout:

- `crates/`: published and internal Rust crates
- `docs/`: repository-level guidance
- `scripts/`: local validation helpers
- `testing/`: validation notes and CI-facing test surfaces
- `.github/workflows/`: GitHub Actions pipelines

## Validation Surface

```bash
./scripts/repo-clean.sh
cargo fmt --check
./scripts/check-file-sizes.sh
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps
```

See [`testing.md`](testing.md) for the repo-level validation surfaces and how to add extended suites.

## Tooling

- Local validation entrypoint lives in [`../scripts/ci.sh`](../scripts/ci.sh)
- Local cleanup entrypoint lives in [`../scripts/repo-clean.sh`](../scripts/repo-clean.sh)
