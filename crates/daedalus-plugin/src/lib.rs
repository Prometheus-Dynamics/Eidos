//! The Eidos Daedalus plugin library (`cdylib`).
//!
//! `cargo build -p eidos-daedalus-plugin --release` builds
//! `libeidos_daedalus_plugin.so` (`.dylib`, `.dll`), exporting the
//! Daedalus `next` C-ABI plugin entry points (`daedalus_plugin_shapes`,
//! `daedalus_plugin_describe`) via [`daedalus_loader::export_plugin!`].
//!
//! A host opens the library with `daedalus_loader::Loader::open` and joins
//! its declarations into a `daedalus_registry::Registry` via `Plugin::join`.
//! In-process Rust hosts that need Eidos's stateful `#[node]` bodies and
//! op-catalog nodes directly link `eidos-daedalus` and call
//! `eidos_daedalus::register`.

use daedalus_loader::export::{NodeDef, PluginDef};

/// Static C-ABI node table exported by the `cdylib` plugin.
///
/// Full stateful Eidos nodes and op-catalog nodes run in-process via
/// `eidos_daedalus::register`; C-ABI stateless nodes can be added here as
/// plain-data wire contracts stabilize.
static NODES: [NodeDef; 0] = [];

// SAFETY: `daedalus_loader::export_plugin!` emits the two `#[unsafe(no_mangle)]`
// entry points (`daedalus_plugin_shapes`, `daedalus_plugin_describe`) that
// `daedalus_loader::Loader` looks up. Expanded once per cdylib.
#[allow(unsafe_code)]
mod __eidos_plugin_export {
    use super::{NODES, PluginDef};

    daedalus_loader::export_plugin!(PluginDef {
        name: eidos_daedalus::PLUGIN_ID,
        backends: &["eidos.cpu"],
        nodes: &NODES,
        made: &[],
        codecs: &[],
        produce: None,
    });
}
