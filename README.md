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

## Embedding Eidos

- **Optimization level.** Eidos's kernels are tuned at `opt-level = 3`. A
  size-optimized build (`"z"` or `"s"`) of the Eidos crates measured about 4x
  slower. An app that builds for size should raise the Eidos crates back to 3:

  ```toml
  [profile.release.package.eidos-frame]
  opt-level = 3
  # ...and likewise eidos-core, eidos-mask, eidos-contour, eidos-aruco,
  # eidos-detectors, and any other eidos-* crate the app uses.
  ```

- **Styx frame types.** Frames are `styx_core::buffer::FrameLease` from
  `styx-core-rs`. An app that pins Styx another way (by path, or by another
  revision) should `[patch]` `styx-core-rs` from
  `https://github.com/Prometheus-Dynamics/Styx.git`. That way both sides share
  one `FrameLease` type. A mismatch gives two distinct `FrameLease` types, and
  apps that pass frames through type-erased graphs only see that at runtime.

## Documentation Index

- [Image operations competitive parity work board](docs/image-ops-roadmap.md): authoritative OpenCV 5/image-rs scope, remaining counts, execution order, and benchmark evidence
- [docs/README.md](docs/README.md): repository documentation index
- [docs/development.md](docs/development.md): repo layout, commands, and validation conventions
- [docs/testing.md](docs/testing.md): default and extended validation surfaces
- [CHANGELOG.md](CHANGELOG.md): release history and notable workspace changes
- [testing/README.md](testing/README.md): local and CI validation entry points
- [scripts/ci.sh](scripts/ci.sh): shared local CI entry point
- [scripts/repo-clean.sh](scripts/repo-clean.sh): pre-commit cleanup and verification entry point
