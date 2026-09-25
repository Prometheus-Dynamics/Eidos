# Eidos

Rust workspace for Eidos.

## Workspace Layout

- `crates/eidos`: facade crate for end users
- `crates/core`: shared core types and errors (`eidos-core`)
- `crates/<area>`: implementation crates keep their `eidos-*` package names while using short folder names
- `examples/`: top-level examples package
- `docs/`: repository-level guides
- `scripts/`: local validation helpers
- `testing/`: validation notes and CI-facing test surfaces
- `.github/workflows/`: GitHub Actions pipelines

## Setup Checklist

1. Update `repository`, `homepage`, and authors in `Cargo.toml`.
2. Adjust feature flags and optional dependencies to fit the domain.
3. Expand `docs/README.md`, `docs/development.md`, `docs/testing.md`, and `testing/README.md`.

## Development

Common workspace commands:

```bash
./scripts/repo-clean.sh
cargo fmt --check
./scripts/check-file-sizes.sh
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps
```

## Documentation Index

- [Image operations competitive parity work board](docs/image-ops-roadmap.md): authoritative OpenCV 5/image-rs scope, remaining counts, execution order, and benchmark evidence
- [docs/README.md](docs/README.md): repository documentation index
- [docs/development.md](docs/development.md): repo layout, commands, and validation conventions
- [docs/testing.md](docs/testing.md): default and extended validation surfaces
- [CHANGELOG.md](CHANGELOG.md): release history and notable workspace changes
- [testing/README.md](testing/README.md): local and CI validation entry points
- [scripts/ci.sh](scripts/ci.sh): shared local CI entry point
- [scripts/repo-clean.sh](scripts/repo-clean.sh): pre-commit cleanup and verification entry point
