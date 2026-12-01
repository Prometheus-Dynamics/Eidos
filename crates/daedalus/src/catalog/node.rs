//! The node every catalog op runs as: its [`OwnedDecl`] from the descriptor
//! and the [`OwnedStep`] that runs the op.
//!
//! Each step instance holds the op built from its current parameters, the
//! parameter values (initialized from graph constants or defaults and updated
//! when a wired parameter cell's version changes), and pooled outputs. Once
//! its outputs have grown, a running step allocates nothing in Eidos code per
//! tick.

use std::any::Any;
use std::sync::Arc;

use daedalus::layers::graph::Lit;
use daedalus_abi::{OwnedStep, Slot as AbiSlot, SlotState, Slots, Step, StepCx, StepEnd};
use daedalus_cpu::steps::{CpuStepBody, Setup};
use daedalus_registry::{OwnedBody, OwnedDecl, OwnedPort, TypeRef};
use daedalus_runner::{read_inline, typed_view};
use daedalus_types::{Scalar, TypeExpr};
use eidos_core::catalog::{
    CatalogOp, OpDescriptor, OpInputs, OpOutputs, ParamKind, ParamSpec, ParamValue,
};

use super::kinds::{Context, OutputSlot, ValueRef, kind_spec};
use crate::frames::FrameRead;
use eidos_core::FrameRef;

/// Most inputs or outputs a catalog op may have; registration refuses a
/// descriptor with more.
pub const MAX_PORTS: usize = 8;

/// The type reference of a parameter's config port.
fn param_type_ref(spec: &ParamSpec) -> TypeRef {
    match spec.kind {
        ParamKind::Bool => TypeRef::Expr(TypeExpr::Scalar(Scalar::Bool)),
        ParamKind::Int { .. } => TypeRef::Expr(TypeExpr::Scalar(Scalar::Int)),
        ParamKind::Float { .. } => TypeRef::Expr(TypeExpr::Scalar(Scalar::Float)),
        ParamKind::Enum(_) => TypeRef::Expr(TypeExpr::Scalar(Scalar::String)),
    }
}

/// `spec`'s default as the constant its port declares: an enum by its
/// variant's name, as a graph writes it. `param_from_lit` gives back exactly
/// `spec.default`.
pub(crate) fn param_default_lit(spec: &ParamSpec) -> Lit {
    match (spec.default, spec.kind) {
        (ParamValue::Bool(v), _) => Lit::Bool(v),
        (ParamValue::Int(v), _) => Lit::Int(v),
        (ParamValue::Float(v), _) => Lit::Float(v),
        (ParamValue::Enum(index), ParamKind::Enum(variants)) => Lit::Str(
            variants
                .get(usize::from(index))
                .map_or("", |variant| variant.name)
                .to_owned(),
        ),
        (ParamValue::Enum(index), _) => Lit::Int(i64::from(index)),
    }
}

/// Converts a Daedalus plan constant [`Lit`] into a coerced [`ParamValue`].
fn param_from_lit(lit: &Lit, spec: &ParamSpec) -> Option<ParamValue> {
    let raw = match lit {
        Lit::Bool(v) => ParamValue::Bool(*v),
        Lit::Int(v) => ParamValue::Int(*v),
        Lit::Float(v) => ParamValue::Float(*v),
        Lit::Str(s) => spec.variant(s)?,
        Lit::Enum {
            name,
            payload: None,
        } => spec.variant(name)?,
        _ => return None,
    };
    spec.coerce(raw)
}

/// Reads a parameter value from a full runtime [`AbiSlot`] cell.
fn read_param_slot(cell: &AbiSlot, spec: &ParamSpec) -> Option<ParamValue> {
    if cell.state != SlotState::Full as u32 {
        return None;
    }
    let raw = match spec.kind {
        ParamKind::Bool => {
            let v = read_inline::<bool>(cell).or_else(|| typed_view::<bool>(cell).copied())?;
            ParamValue::Bool(v)
        }
        ParamKind::Int { .. } => {
            let v = read_inline::<i64>(cell)
                .or_else(|| typed_view::<i64>(cell).copied())
                .or_else(|| read_inline::<i32>(cell).map(i64::from))
                .or_else(|| typed_view::<i32>(cell).map(|v| i64::from(*v)))
                .or_else(|| read_inline::<u32>(cell).map(i64::from))
                .or_else(|| typed_view::<u32>(cell).map(|v| i64::from(*v)))
                .or_else(|| read_inline::<u8>(cell).map(i64::from))
                .or_else(|| typed_view::<u8>(cell).map(|v| i64::from(*v)))?;
            ParamValue::Int(v)
        }
        ParamKind::Float { .. } => {
            let v = read_inline::<f64>(cell)
                .or_else(|| typed_view::<f64>(cell).copied())
                .or_else(|| read_inline::<f32>(cell).map(f64::from))
                .or_else(|| typed_view::<f32>(cell).map(|v| f64::from(*v)))?;
            ParamValue::Float(v)
        }
        ParamKind::Enum(_) => {
            if let Some(s) = typed_view::<String>(cell) {
                spec.variant(s)?
            } else {
                let s = core::str::from_utf8(cell.bytes()?).ok()?;
                spec.variant(s)?
            }
        }
    };
    spec.coerce(raw)
}

/// A catalog node's runtime step state.
struct CatalogStep {
    descriptor: &'static OpDescriptor,
    /// The graph node this step runs: an op failure is reported at it.
    node: u32,
    op: Option<Box<dyn CatalogOp>>,
    /// Baseline values from plan constants (or `spec.default`).
    defaults: Vec<ParamValue>,
    /// Active parameter values, parallel to `descriptor.params`.
    values: Vec<ParamValue>,
    /// Last observed `cell.version` for wired parameter inputs.
    param_versions: Vec<Option<u32>>,
    outputs: Vec<Box<dyn OutputSlot>>,
}

impl CatalogStep {
    fn from_setup(descriptor: &'static OpDescriptor, setup: &Setup<'_>) -> Result<Self, String> {
        let mut defaults = Vec::with_capacity(descriptor.params.len());
        for spec in descriptor.params {
            let direct = setup
                .consts
                .iter()
                .find(|one| one.node == setup.node && one.port == spec.name)
                .map(|one| one.value);
            let value = if let Some(lit) = direct {
                param_from_lit(lit, spec).ok_or_else(|| {
                    format!(
                        "{}: invalid constant for parameter `{}`",
                        descriptor.name, spec.name
                    )
                })?
            } else if let Some(lit) = setup.config_field(spec.name) {
                param_from_lit(lit, spec).ok_or_else(|| {
                    format!(
                        "{}: invalid constant for parameter `{}`",
                        descriptor.name, spec.name
                    )
                })?
            } else {
                spec.default
            };
            defaults.push(value);
        }
        let op = (descriptor.instantiate)(&defaults)
            .map_err(|e| format!("{}: instantiate failed: {e}", descriptor.name))?;
        let outputs = descriptor
            .outputs
            .iter()
            .map(|port| kind_spec(port.kind).slot())
            .collect();
        Ok(Self {
            descriptor,
            node: setup.node.0,
            op: Some(op),
            values: defaults.clone(),
            defaults,
            param_versions: vec![None; descriptor.params.len()],
            outputs,
        })
    }

    fn refresh(&mut self, param_cells: &[AbiSlot], cx: &mut StepCx) -> Result<(), &'static str> {
        let mut changed = self.op.is_none();
        for (idx, spec) in self.descriptor.params.iter().enumerate() {
            let cell = param_cells.get(idx);
            let version = cell
                .filter(|c| c.state == SlotState::Full as u32)
                .map(|c| c.version);
            if version == self.param_versions[idx] {
                continue;
            }
            changed = true;
            self.param_versions[idx] = version;
            self.values[idx] = cell
                .and_then(|c| read_param_slot(c, spec))
                .unwrap_or(self.defaults[idx]);
        }
        if changed {
            let op = (self.descriptor.instantiate)(&self.values).map_err(|e| {
                cx.detail_fmt(format_args!("{}: {e}", self.descriptor.name));
                "eidos catalog op instantiate failed"
            })?;
            self.op = Some(op);
        }
        Ok(())
    }
}

impl OwnedStep for CatalogStep {
    fn run(&mut self, slots: &mut Slots, cx: &mut StepCx) -> StepEnd {
        let data_in_len = self.descriptor.inputs.len();
        let param_len = self.descriptor.params.len();
        let total_in = data_in_len + param_len;
        let out_len = self.descriptor.outputs.len();
        let all_cells = slots.as_mut_slice();
        if all_cells.len() < total_in + out_len {
            cx.fault(None, "eidos catalog op slot count mismatch");
            return StepEnd::Fault;
        }
        let (in_cells, out_cells) = all_cells.split_at_mut(total_in);
        let (data_cells, param_cells) = in_cells.split_at(data_in_len);

        if let Err(reason) = self.refresh(param_cells, cx) {
            cx.fault(None, reason);
            return StepEnd::Fault;
        }

        let mut context = Context::default();
        // What each input cell carries: borrowed, or a frame's lease share.
        let mut read: [Option<ValueRef<'_>>; MAX_PORTS] = [const { None }; MAX_PORTS];
        for ((port, cell), slot) in self
            .descriptor
            .inputs
            .iter()
            .zip(data_cells.iter())
            .zip(read.iter_mut())
        {
            if cell.state != SlotState::Full as u32 {
                if port.optional {
                    continue;
                }
                cx.detail_fmt(format_args!(
                    "{}: missing required input `{}`",
                    self.descriptor.name, port.name
                ));
                cx.fault(None, "missing required input");
                return StepEnd::Fault;
            }
            match kind_spec(port.kind).read_slot(cell, &mut context) {
                Some(value) => *slot = Some(value),
                None => {
                    cx.detail_fmt(format_args!(
                        "{}: input `{}` is not a {} value",
                        self.descriptor.name,
                        port.name,
                        port.kind.name()
                    ));
                    cx.fault(None, "input type mismatch");
                    return StepEnd::Fault;
                }
            }
        }

        let mut inputs: [Option<&dyn Any>; MAX_PORTS] = [None; MAX_PORTS];
        for (input, value) in inputs.iter_mut().zip(read.iter()) {
            *input = value.as_ref().map(ValueRef::get);
        }
        // Each frame input read in place for the call (its CPU window held
        // open until the op returns), whoever made it.
        let mut frame_reads: [Option<FrameRead<'_>>; MAX_PORTS] = [const { None }; MAX_PORTS];
        for ((port, frame), value) in self
            .descriptor
            .inputs
            .iter()
            .zip(frame_reads.iter_mut())
            .zip(read.iter())
        {
            match value.as_ref().and_then(ValueRef::frame) {
                Some(Ok(read)) => *frame = Some(read),
                Some(Err(err)) => {
                    cx.detail_fmt(format_args!(
                        "{}: input `{}`: {err}",
                        self.descriptor.name, port.name
                    ));
                    cx.fail(self.node, &crate::faults::fault_of(&err));
                    return StepEnd::Fault;
                }
                None => {}
            }
        }
        let mut frames: [Option<FrameRef<'_>>; MAX_PORTS] = [None; MAX_PORTS];
        for (frame, read) in frames.iter_mut().zip(frame_reads.iter()) {
            *frame = read.as_ref().map(FrameRead::frame_ref);
        }

        let Some(op) = self.op.as_mut() else {
            return StepEnd::Done;
        };

        let mut placeholders = [(); MAX_PORTS];
        let mut values: [&mut dyn Any; MAX_PORTS] = placeholders
            .each_mut()
            .map(|placeholder| placeholder as &mut dyn Any);
        for (slot, value) in self.outputs.iter_mut().zip(values.iter_mut()) {
            match slot.prepare() {
                Ok(out_ref) => *value = out_ref,
                Err(reason) => {
                    cx.fault(None, reason);
                    return StepEnd::Fault;
                }
            }
        }

        if let Err(err) = op.apply(
            &OpInputs::with_frames(&inputs[..data_in_len], &frames[..data_in_len]),
            &mut OpOutputs::new(&mut values[..out_len]),
        ) {
            cx.detail_fmt(format_args!("{}: {err}", self.descriptor.name));
            cx.fail(self.node, &crate::faults::fault_of(&err));
            return StepEnd::Fault;
        }

        for (slot, out_cell) in self.outputs.iter_mut().zip(out_cells.iter_mut()) {
            if let Err(reason) = slot.push(out_cell, &context) {
                cx.fault(None, reason);
                return StepEnd::Fault;
            }
        }
        StepEnd::Done
    }
}

/// Builds the [`OwnedDecl`] for `descriptor` under `id`, backed by a
/// [`CpuStepBody`] on the `"cpu"` backend.
pub(crate) fn owned_decl(descriptor: &'static OpDescriptor, id: String) -> OwnedDecl {
    let mut inputs = Vec::with_capacity(descriptor.inputs.len() + descriptor.params.len());
    for port in descriptor.inputs {
        let kind = kind_spec(port.kind);
        let mut owned = OwnedPort::new(port.name, kind.type_ref());
        owned.optional = port.optional;
        inputs.push(owned);
    }
    for spec in descriptor.params {
        let mut owned = OwnedPort::new(spec.name, param_type_ref(spec));
        owned.optional = true;
        owned.label = spec.label.to_owned();
        owned.unit = spec.unit.to_owned();
        owned.description = spec.summary.to_owned();
        // The planner writes it as the node's constant when the graph sets
        // none; `CatalogStep::from_setup` reads it back as `spec.default`
        // (`param_default_lit` round-trips exactly).
        owned.default = Some(param_default_lit(spec));
        inputs.push(owned);
    }
    let outputs = descriptor
        .outputs
        .iter()
        .map(|port| OwnedPort::new(port.name, kind_spec(port.kind).type_ref()))
        .collect();
    let body = OwnedBody::code(
        "cpu",
        &id,
        Arc::new(CpuStepBody::new(move |setup| {
            CatalogStep::from_setup(descriptor, setup).map(Step::boxed)
        })),
    );
    OwnedDecl::new(
        id,
        format!("eidos_catalog::{}", descriptor.name),
        inputs,
        outputs,
        body,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every catalog parameter's declared port default reads back as exactly
    /// its `spec.default`, so a node the planner gives that constant starts
    /// where it started with no constant (CATALOG-PARAM-META).
    #[test]
    fn every_param_default_round_trips_through_its_port_constant() {
        let mut count = 0;
        for descriptor in super::super::descriptors() {
            for spec in descriptor.params {
                let lit = param_default_lit(spec);
                let back = param_from_lit(&lit, spec);
                let same = match (back, spec.default) {
                    (Some(ParamValue::Float(a)), ParamValue::Float(b)) => {
                        a.to_bits() == b.to_bits()
                    }
                    (Some(a), b) => a == b,
                    (None, _) => false,
                };
                assert!(
                    same,
                    "{}.{}: default {:?} as {lit:?} reads back as {back:?}",
                    descriptor.name, spec.name, spec.default
                );
                count += 1;
            }
        }
        assert!(count > 400, "{count} parameters");
    }

    /// Each parameter port carries the spec's label, unit, summary and default.
    #[test]
    fn param_ports_carry_label_unit_description_and_default() {
        for descriptor in super::super::descriptors() {
            let decl = owned_decl(descriptor, format!("test:{}", descriptor.name));
            for spec in descriptor.params {
                let port = decl
                    .inputs
                    .iter()
                    .find(|port| port.name == spec.name)
                    .unwrap_or_else(|| panic!("{}.{}", descriptor.name, spec.name));
                assert!(!spec.label.is_empty(), "{}.{}", descriptor.name, spec.name);
                assert_eq!(port.label, spec.label);
                assert_eq!(port.unit, spec.unit);
                assert_eq!(port.description, spec.summary);
                assert_eq!(port.default, Some(param_default_lit(spec)));
                assert!(port.optional);
            }
        }
        let unit = |op: &str, param: &str| {
            let descriptor = super::super::descriptor(op).expect(op);
            let spec = descriptor
                .params
                .iter()
                .find(|spec| spec.name == param)
                .expect(param);
            (spec.label, spec.unit)
        };
        assert_eq!(unit("filter.gaussian_blur", "radius"), ("Radius", "px"));
        assert_eq!(unit("color.mask", "min_h"), ("Min h", "deg"));
        assert_eq!(unit("filter.gaussian_blur", "border"), ("Border", ""));
    }
}
