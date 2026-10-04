//! The Eidos Daedalus nodes as a native Daedalus plugin library.
//!
//! `cargo build -p eidos-daedalus-plugin --release` builds
//! `libeidos_daedalus_plugin.so` (`.dylib`, `.dll`), exporting
//! `eidos_daedalus::EidosPlugin` through `daedalus::export_plugin!`. A host
//! loads it with `daedalus::PluginLibrary::load` and installs it with
//! `install_into` after installing `styx_core::daedalus::StyxFramesPlugin`,
//! which owns the frame type.
//!
//! Daedalus passes Rust types across this boundary, so the host and the
//! library must come from one workspace, lockfile and toolchain with the
//! same Daedalus boundary features; `install_into` checks the build
//! fingerprint and refuses a mismatched library (see Daedalus's
//! `docs/dynamic-plugins.md`). Turn on the same `simd`/`neon`/`x86`/`rayon`
//! features the host uses for Eidos.

// The plugin declares `styx.frames` as its dependency, and the library
// links Styx's frame plugin so schema extraction resolves the frame type in
// the library's own registry; a host still installs `StyxFramesPlugin`
// itself before `install_into`.
//
// SAFETY: `export_plugin!` emits the two `#[unsafe(no_mangle)]` entry
// points Daedalus's loader looks up (`daedalus_plugin_abi_version` and
// `daedalus_plugin_descriptor`). This is their only definition in the
// library, so no other symbol of those names can clash with them.
#[allow(unsafe_code)]
mod export {
    daedalus::export_plugin!(
        eidos_daedalus::EidosPlugin,
        deps[styx_core::daedalus::StyxFramesPlugin]
    );
}
