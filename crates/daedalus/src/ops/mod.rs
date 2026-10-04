//! The broader op set as nodes, declared table-style over the typed op APIs.
//!
//! Each row of an `op_nodes!` table names a node, its config ports (as in
//! `node_config!`), how to build the op from its config and how to apply
//! it. The row's shape decides the ports and the output:
//!
//! | Shape | Inputs | Output |
//! | --- | --- | --- |
//! | `luma` | `frame` | `frame`: R8, written as the op's `LumaFrame` |
//! | `luma_in_place` | `frame` | `frame`: the frame's luma, then the op in place |
//! | `edge` | `frame` | `frame`: R8, written as the op's `EdgeFrame` |
//! | `threshold` | `frame` | `mask` (`eidos:mask`) |
//! | `mask_to_mask` | `mask` | `mask` |
//! | `mask_in_place` | `mask` | `mask`: a copy, then the op in place |
//!
//! Ops whose arguments are not a fixed config (geometry, colour conversion,
//! luma extraction) and the motion nodes, which keep the previous frame, are
//! written out in `geometry`, `color` and `motion` over the same output
//! helpers.
//!
//! Frames travel as Styx frames (`styx:framelease`) and masks as
//! `eidos:mask`, so ops chain with each other and with the ArUco nodes.
//! Like those, every op node keeps its op (rebuilt only when its config
//! changes) and pooled outputs in its node state, so the node layer makes no
//! heap allocation per frame once the outputs have grown.

pub(crate) mod shape;

mod color;
mod filter;
mod geometry;
mod mask;
mod motion;

pub use color::*;
pub use filter::*;
pub use geometry::*;
pub use mask::*;
pub use motion::*;

/// Declares op nodes and a plugin struct registering them, one row per
/// node:
///
/// ```ignore
/// op_nodes! {
///     plugin FilterNodes;
///     /// Gaussian blur of the luma plane.
///     luma gaussian_blur("filter.gaussian_blur", "Gaussian blur", GaussianBlurState)
///     GaussianBlurConfig {
///         /// Kernel radius in pixels.
///         radius: u32 = 2, range(1, 31);
///     }
///     op GaussianBlur = |config| GaussianBlur::new(...),
///     apply |op, src, dst| op.apply(FrameToFrameArgs { src, dst });
/// }
/// ```
///
/// `src` is the input frame (or mask) and `dst` the output raster; the
/// config binding (`config` above) is in scope in `apply` too. The summary
/// is taken as `tt`: `#[node]` takes an id expression, but its summary must
/// be a plain literal, and a `literal` fragment reaches it wrapped in an
/// invisible group.
macro_rules! op_nodes {
    (
        plugin $plugin:ident;
        $(
            $(#[doc = $doc:literal])*
            $shape:ident $fn:ident($id:literal, $summary:tt, $state:ident)
            $config:ident { $($fields:tt)* }
            op $op_ty:ty = |$c:ident| $build:expr,
            apply |$op:ident, $src:ident, $dst:ident| $apply:expr;
        )*
    ) => {
        $(
            $crate::config::node_config! {
                $(#[doc = $doc])*
                pub struct $config { $($fields)* }
            }

            $crate::ops::op_node! {
                $shape [$($doc)*] $fn($id, $summary, $state) $config $op_ty,
                |$c| $build,
                |$op, $src, $dst| $apply
            }
        )*

        /// The nodes of this table, registered by `EidosPlugin`.
        #[::daedalus::plugin(id = "eidos", nodes($($fn),*))]
        pub struct $plugin;
    };
}

/// One op node of a shape: its state and node function.
macro_rules! op_node {
    (
        luma [$($doc:literal)*] $fn:ident($id:literal, $summary:tt, $state:ident)
        $config:ident $op_ty:ty,
        |$c:ident| $build:expr,
        |$op:ident, $src:ident, $dst:ident| $apply:expr
    ) => {
        #[derive(Default)]
        pub struct $state {
            op: $crate::support::CachedStage<$config, $op_ty>,
            outputs: $crate::ops::shape::FrameOutputs<::eidos_core::LumaFrame>,
        }

        $(#[doc = $doc])*
        #[::daedalus::macros::node(
            id = $id,
            summary = $summary,
            inputs("frame", config = $config),
            outputs("frame"),
            state($state)
        )]
        pub fn $fn(
            frame: &::eidos_core::FrameLease,
            config: $config,
            state: &mut $state,
        ) -> Result<::std::sync::Arc<::eidos_core::FrameLease>, ::daedalus::runtime::NodeError> {
            let $op = state.op.get(config, |$c: &$config| $build);
            let $c = &config;
            let _ = $c;
            state.outputs.write_like(frame, |$dst| {
                let $src = frame;
                $apply
            })
        }
    };

    (
        luma_in_place [$($doc:literal)*] $fn:ident($id:literal, $summary:tt, $state:ident)
        $config:ident $op_ty:ty,
        |$c:ident| $build:expr,
        |$op:ident, $src:ident, $dst:ident| $apply:expr
    ) => {
        #[derive(Default)]
        pub struct $state {
            op: $crate::support::CachedStage<$config, $op_ty>,
            outputs: $crate::ops::shape::FrameOutputs<::eidos_core::LumaFrame>,
        }

        $(#[doc = $doc])*
        #[::daedalus::macros::node(
            id = $id,
            summary = $summary,
            inputs("frame", config = $config),
            outputs("frame"),
            state($state)
        )]
        pub fn $fn(
            frame: &::eidos_core::FrameLease,
            config: $config,
            state: &mut $state,
        ) -> Result<::std::sync::Arc<::eidos_core::FrameLease>, ::daedalus::runtime::NodeError> {
            let $op = state.op.get(config, |$c: &$config| $build);
            let $c = &config;
            let _ = $c;
            state.outputs.write_like(frame, |$dst| {
                $crate::ops::shape::copy_luma(frame, $dst.as_frame_mut())?;
                let $src = frame;
                let _ = $src;
                $apply
            })
        }
    };

    (
        edge [$($doc:literal)*] $fn:ident($id:literal, $summary:tt, $state:ident)
        $config:ident $op_ty:ty,
        |$c:ident| $build:expr,
        |$op:ident, $src:ident, $dst:ident| $apply:expr
    ) => {
        #[derive(Default)]
        pub struct $state {
            op: $crate::support::CachedStage<$config, $op_ty>,
            outputs: $crate::ops::shape::FrameOutputs<::eidos_core::EdgeFrame>,
        }

        $(#[doc = $doc])*
        #[::daedalus::macros::node(
            id = $id,
            summary = $summary,
            inputs("frame", config = $config),
            outputs("frame"),
            state($state)
        )]
        pub fn $fn(
            frame: &::eidos_core::FrameLease,
            config: $config,
            state: &mut $state,
        ) -> Result<::std::sync::Arc<::eidos_core::FrameLease>, ::daedalus::runtime::NodeError> {
            let $op = state.op.get(config, |$c: &$config| $build);
            let $c = &config;
            let _ = $c;
            state.outputs.write_like(frame, |$dst| {
                let $src = frame;
                $apply
            })
        }
    };

    (
        threshold [$($doc:literal)*] $fn:ident($id:literal, $summary:tt, $state:ident)
        $config:ident $op_ty:ty,
        |$c:ident| $build:expr,
        |$op:ident, $src:ident, $dst:ident| $apply:expr
    ) => {
        #[derive(Default)]
        pub struct $state {
            op: $crate::support::CachedStage<$config, $op_ty>,
            outputs: $crate::ops::shape::MaskOutputs,
        }

        $(#[doc = $doc])*
        #[::daedalus::macros::node(
            id = $id,
            summary = $summary,
            inputs("frame", config = $config),
            outputs("mask"),
            state($state)
        )]
        pub fn $fn(
            frame: &::eidos_core::FrameLease,
            config: $config,
            state: &mut $state,
        ) -> Result<::std::sync::Arc<$crate::types::Mask>, ::daedalus::runtime::NodeError> {
            let $op = state.op.get(config, |$c: &$config| $build);
            let $c = &config;
            let _ = $c;
            state.outputs.write_like(frame, |$dst| {
                let $src = frame;
                $apply
            })
        }
    };

    (
        mask_to_mask [$($doc:literal)*] $fn:ident($id:literal, $summary:tt, $state:ident)
        $config:ident $op_ty:ty,
        |$c:ident| $build:expr,
        |$op:ident, $src:ident, $dst:ident| $apply:expr
    ) => {
        #[derive(Default)]
        pub struct $state {
            op: $crate::support::CachedStage<$config, $op_ty>,
            outputs: $crate::ops::shape::MaskOutputs,
        }

        $(#[doc = $doc])*
        #[::daedalus::macros::node(
            id = $id,
            summary = $summary,
            inputs("mask", config = $config),
            outputs("mask"),
            state($state)
        )]
        pub fn $fn(
            mask: &$crate::types::Mask,
            config: $config,
            state: &mut $state,
        ) -> Result<::std::sync::Arc<$crate::types::Mask>, ::daedalus::runtime::NodeError> {
            let $op = state.op.get(config, |$c: &$config| $build);
            let $c = &config;
            let _ = $c;
            let timestamp = mask.mask.as_frame().meta().timestamp;
            state.outputs.write(mask.placement, timestamp, |$dst| {
                let $src = &mask.mask;
                $apply
            })
        }
    };

    (
        mask_in_place [$($doc:literal)*] $fn:ident($id:literal, $summary:tt, $state:ident)
        $config:ident $op_ty:ty,
        |$c:ident| $build:expr,
        |$op:ident, $src:ident, $dst:ident| $apply:expr
    ) => {
        #[derive(Default)]
        pub struct $state {
            op: $crate::support::CachedStage<$config, $op_ty>,
            copy: ::eidos_mask::MaskCopy,
            outputs: $crate::ops::shape::MaskOutputs,
        }

        $(#[doc = $doc])*
        #[::daedalus::macros::node(
            id = $id,
            summary = $summary,
            inputs("mask", config = $config),
            outputs("mask"),
            state($state)
        )]
        pub fn $fn(
            mask: &$crate::types::Mask,
            config: $config,
            state: &mut $state,
        ) -> Result<::std::sync::Arc<$crate::types::Mask>, ::daedalus::runtime::NodeError> {
            let $state { op, copy, outputs } = state;
            let $op = op.get(config, |$c: &$config| $build);
            let $c = &config;
            let _ = $c;
            let timestamp = mask.mask.as_frame().meta().timestamp;
            outputs.write(mask.placement, timestamp, |$dst| {
                copy.apply(::eidos_mask::MaskCopyArgs {
                    src: &mask.mask,
                    dst: $dst,
                    roi: None,
                })?;
                let $src = &mask.mask;
                let _ = $src;
                $apply
            })
        }
    };
}

pub(crate) use {op_node, op_nodes};
