//! The camera calibration graph: one `calibration.camera` node between the
//! host's camera frames and its calibration session.
//!
//! The host feeds the camera's `styx:frame` as it comes, or a camera source
//! node (Styx's `styx.source`, in its own plugin) gives it; the node reads the
//! frame's luma in place and builds its half level itself, so no converter
//! node is wired here and the planner places none: a conversion between a
//! source of another plugin and this node would copy the frame, which
//! `styx:frame` refuses. Every edge is `LatestOnly`: the node always takes the newest
//! frame, and frames that arrive while it works are dropped, never queued.
//!
//! Host inputs: [`ports::FRAME`]; the held commands [`ports::SOLVE`],
//! [`ports::CAPTURE`] and [`ports::RESET`] (counters: a command is a new
//! value, read in place every tick); and [`ports::DROP_VIEWS`], a `consume`
//! input: a feed wakes the node, which reads the ids once. A held input wakes
//! nothing, and a value the node does not read in place (the ids) would reach
//! it through a copy step that only ever ran once. [`ports::VIEW_ID`] (a kept
//! view's id) is consumed the same way. Host outputs: [`ports::FRAME_JSON`]
//! every tick, [`ports::RESULT_JSON`] when a solve ends, [`ports::VIEW_JSON`]
//! for each [`ports::VIEW_ID`], and [`ports::PREVIEW`] with
//! [`CalibrationTemplate::preview`].

use daedalus::layers::graph::{GraphBody, GraphDoc, Lit};
use daedalus_types::Typed;

use super::{Builder, TemplateError, ToLit, document, host_value_to_lit, ports};
use crate::calibration::{CalibrationTarget, CalibrationViewIds, CaptureMode};
use crate::ids;
use crate::mapping::LensSetting;
use crate::types::FRAME_TYPE_KEY;

/// A calibration session's graph: the target, the lens model, how views are
/// kept, and whether a preview frame comes out.
#[derive(Clone, Debug, PartialEq)]
pub struct CalibrationTemplate {
    pub target: CalibrationTarget,
    pub lens_model: LensSetting,
    pub capture: CaptureMode,
    pub preview: bool,
}

impl CalibrationTemplate {
    /// `target` with the lens chosen from the views, manual capture and a
    /// preview: the settings of an interactive calibration page.
    pub fn new(target: CalibrationTarget) -> Self {
        Self {
            target,
            lens_model: LensSetting::Auto,
            capture: CaptureMode::Manual,
            preview: true,
        }
    }
}

impl ToLit for CaptureMode {
    fn to_lit(&self) -> Lit {
        Lit::Str(self.name().to_owned())
    }
}

fn target_lit(target: &CalibrationTarget) -> Lit {
    host_value_to_lit(target.to_host_value())
}

/// The calibration graph of `template`.
pub fn calibration_graph(template: &CalibrationTemplate) -> Result<GraphBody, TemplateError> {
    let mut b = Builder::new();
    b.host_input(ports::FRAME, FRAME_TYPE_KEY, false);
    for command in [ports::SOLVE, ports::CAPTURE, ports::RESET] {
        b.host_input(command, <u64 as Typed>::KEY.as_str(), true);
    }
    b.host_input(
        ports::DROP_VIEWS,
        <CalibrationViewIds as Typed>::KEY.as_str(),
        false,
    );
    b.host_input(ports::VIEW_ID, <u64 as Typed>::KEY.as_str(), false);
    b.add_node(ids::CALIBRATION_CAMERA, "calibration");
    b.from_host(ports::FRAME, "calibration", "frame");
    b.from_host(ports::SOLVE, "calibration", "solve");
    b.from_host(ports::CAPTURE, "calibration", "capture");
    b.from_host(ports::RESET, "calibration", "reset");
    b.from_host(ports::DROP_VIEWS, "calibration", "drop_views");
    b.from_host(ports::VIEW_ID, "calibration", "view_id");
    b.set_const("calibration", "target", target_lit(&template.target));
    b.set_config("calibration", "lens_model", template.lens_model.to_lit());
    b.set_config("calibration", "capture_mode", template.capture.to_lit());
    b.set_config("calibration", "preview", template.preview.to_lit());
    b.to_host(
        "calibration",
        "frame_json",
        ports::FRAME_JSON,
        <String as Typed>::KEY.as_str(),
    );
    b.to_host(
        "calibration",
        "result_json",
        ports::RESULT_JSON,
        <String as Typed>::KEY.as_str(),
    );
    b.to_host(
        "calibration",
        "view_json",
        ports::VIEW_JSON,
        <String as Typed>::KEY.as_str(),
    );
    if template.preview {
        b.to_host("calibration", "preview", ports::PREVIEW, FRAME_TYPE_KEY);
    }
    Ok(b.build())
}

/// [`calibration_graph`] as a graph document.
pub fn calibration_document(template: &CalibrationTemplate) -> Result<GraphDoc, TemplateError> {
    Ok(document(calibration_graph(template)?))
}
