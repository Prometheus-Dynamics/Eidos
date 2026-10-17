//! The node every catalog op runs as: its declaration from the descriptor
//! and the handler that runs the op.
//!
//! A node's state (in Daedalus's per-node slot) holds the op built from the
//! current parameters, the parameter values and the payloads they were read
//! from, and pooled outputs. Parameters are read again, and the op rebuilt,
//! only when a parameter payload changes (a patched constant, or a new value
//! on a connected edge), so a running node allocates nothing in Eidos code
//! once its outputs have grown.

use std::any::Any;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Mutex;

use daedalus::data::model::{EnumVariant, TypeExpr, Value, ValueType};
use daedalus::registry::capability::{NodeDecl, PortDecl};
use daedalus::runtime::{ExecutionContext, NodeError, NodeIo, RuntimeNode};
use daedalus::transport::Payload;
use eidos_core::FrameLease;
use eidos_core::catalog::{
    CatalogOp, OpDescriptor, OpInputs, OpOutputs, ParamKind, ParamSpec, ParamValue,
};

use super::kinds::{Context, OutputSlot, kind_spec};
use crate::support::{node_error, wait_complete};

/// Most inputs or outputs a catalog op may have; the plugin refuses a
/// descriptor with more.
pub const MAX_PORTS: usize = 8;

/// The schema of a parameter's config port.
fn param_type(spec: &ParamSpec) -> TypeExpr {
    match spec.kind {
        ParamKind::Bool => TypeExpr::Scalar(ValueType::Bool),
        ParamKind::Int { .. } => TypeExpr::Scalar(ValueType::Int),
        ParamKind::Float { .. } => TypeExpr::Scalar(ValueType::Float),
        ParamKind::Enum(variants) => TypeExpr::Enum(
            variants
                .iter()
                .map(|variant| EnumVariant {
                    name: variant.name.to_owned(),
                    ty: None,
                })
                .collect(),
        ),
    }
}

/// A parameter value as a graph constant.
pub(crate) fn param_constant(spec: &ParamSpec, value: ParamValue) -> Value {
    match (spec.kind, value) {
        (ParamKind::Enum(variants), ParamValue::Enum(index)) => variants
            .get(usize::from(index))
            .map_or(Value::Unit, |variant| {
                Value::String(Cow::Borrowed(variant.name))
            }),
        (_, ParamValue::Bool(value)) => Value::Bool(value),
        (_, ParamValue::Int(value)) => Value::Int(value),
        (_, ParamValue::Float(value)) => Value::Float(value),
        (_, ParamValue::Enum(index)) => Value::Int(i64::from(index)),
    }
}

/// The value of parameter `spec` a payload holds: a graph constant (a
/// variant by name, case-insensitive, or by index) or a typed value from an
/// edge, coerced to the parameter's kind and range.
fn read_param(payload: &Payload, spec: &ParamSpec) -> Option<ParamValue> {
    let value = if let Some(value) = payload.get_ref::<Value>() {
        match value {
            Value::Bool(value) => ParamValue::Bool(*value),
            Value::Int(value) => ParamValue::Int(*value),
            Value::Float(value) => ParamValue::Float(*value),
            Value::String(name) => spec.variant(name)?,
            Value::Enum(variant) if variant.value.is_none() => spec.variant(&variant.name)?,
            _ => return None,
        }
    } else if let Some(value) = payload.get_ref::<bool>() {
        ParamValue::Bool(*value)
    } else if let Some(value) = payload.get_ref::<i64>() {
        ParamValue::Int(*value)
    } else if let Some(value) = payload.get_ref::<i32>() {
        ParamValue::Int(i64::from(*value))
    } else if let Some(value) = payload.get_ref::<u32>() {
        ParamValue::Int(i64::from(*value))
    } else if let Some(value) = payload.get_ref::<u8>() {
        ParamValue::Int(i64::from(*value))
    } else if let Some(value) = payload.get_ref::<f64>() {
        ParamValue::Float(*value)
    } else if let Some(value) = payload.get_ref::<f32>() {
        ParamValue::Float(f64::from(*value))
    } else {
        spec.variant(payload.get_ref::<String>()?)?
    };
    spec.coerce(value)
}

/// The declaration of `descriptor`'s node under `id`: its inputs (data
/// ports, then a config port per parameter, with its default as a
/// constant), its outputs, and metadata (summary, operation id, and each
/// parameter's description and range).
pub(crate) fn node_decl(descriptor: &'static OpDescriptor, id: &str) -> NodeDecl {
    let mut decl = NodeDecl::new(id).label(descriptor.summary);
    for port in descriptor.inputs {
        let kind = kind_spec(port.kind);
        let mut decl_port = PortDecl::new(port.name, kind.key).schema(kind.schema());
        if port.optional {
            decl_port = decl_port.optional();
        }
        decl = decl.input(decl_port);
    }
    let mut metadata = BTreeMap::new();
    for spec in descriptor.params {
        let ty = param_type(spec);
        let key = daedalus::runtime::transport::typeexpr_transport_key(&ty);
        decl = decl.input(
            PortDecl::new(spec.name, key)
                .schema(ty)
                .const_value(param_constant(spec, spec.default)),
        );
        if !spec.summary.is_empty() {
            metadata.insert(
                format!("inputs.{}.description", spec.name),
                Value::String(Cow::Borrowed(spec.summary)),
            );
        }
        let range = match spec.kind {
            ParamKind::Int { min, max } => Some((Value::Int(min), Value::Int(max))),
            ParamKind::Float { min, max } => Some((Value::Float(min), Value::Float(max))),
            ParamKind::Bool | ParamKind::Enum(_) => None,
        };
        if let Some((min, max)) = range {
            metadata.insert(format!("inputs.{}.min", spec.name), min);
            metadata.insert(format!("inputs.{}.max", spec.name), max);
        }
    }
    for port in descriptor.outputs {
        let kind = kind_spec(port.kind);
        decl = decl.output(PortDecl::new(port.name, kind.key).schema(kind.schema()));
    }
    decl = decl
        .metadata("summary", Value::String(Cow::Borrowed(descriptor.summary)))
        .metadata(
            "eidos.operation",
            Value::String(Cow::Borrowed(descriptor.name)),
        )
        .metadata(
            "eidos.operation_id",
            Value::Int(i64::from(descriptor.id as u16)),
        );
    for (key, value) in metadata {
        decl = decl.metadata(key, value);
    }
    decl
}

/// A catalog node's state between calls.
struct NodeState {
    op: Option<Box<dyn CatalogOp>>,
    /// Parameter values, parallel to the descriptor's parameters.
    values: Vec<ParamValue>,
    /// The payload each value was read from.
    sources: Vec<Option<Payload>>,
    outputs: Vec<Box<dyn OutputSlot>>,
}

impl NodeState {
    fn new(descriptor: &OpDescriptor) -> Self {
        Self {
            op: None,
            values: descriptor.params.iter().map(|spec| spec.default).collect(),
            sources: vec![None; descriptor.params.len()],
            outputs: descriptor
                .outputs
                .iter()
                .map(|port| kind_spec(port.kind).slot())
                .collect(),
        }
    }

    /// Reads the parameters when a parameter payload changed, and rebuilds
    /// the op then (or when there is none yet).
    fn refresh(&mut self, descriptor: &'static OpDescriptor, io: &NodeIo) -> Result<(), NodeError> {
        let mut changed = self.op.is_none();
        for ((spec, value), source) in descriptor
            .params
            .iter()
            .zip(&mut self.values)
            .zip(&mut self.sources)
        {
            let payload = io.get_payload(spec.name);
            let same = match (payload, source.as_ref()) {
                (Some(now), Some(before)) => now.shares_storage(before),
                (None, None) => true,
                _ => false,
            };
            if same {
                continue;
            }
            changed = true;
            *value = payload
                .and_then(|payload| read_param(payload, spec))
                .unwrap_or(spec.default);
            *source = payload.cloned();
        }
        if changed {
            self.op = Some((descriptor.instantiate)(&self.values).map_err(node_error)?);
        }
        Ok(())
    }

    fn run(&mut self, descriptor: &'static OpDescriptor, io: &mut NodeIo) -> Result<(), NodeError> {
        self.refresh(descriptor, io)?;
        let mut context = Context::default();
        let mut inputs: [Option<&dyn Any>; MAX_PORTS] = [None; MAX_PORTS];
        for (port, slot) in descriptor.inputs.iter().zip(&mut inputs) {
            match io.get_payload(port.name) {
                Some(payload) => {
                    // A sliced frame is read once complete.
                    if let Some(frame) = payload.get_ref::<FrameLease>() {
                        wait_complete(frame)?;
                    }
                    *slot = Some(
                        kind_spec(port.kind)
                            .read(payload, &mut context)
                            .ok_or_else(|| {
                                NodeError::InvalidInput(format!(
                                    "{}: input `{}` is not a {} value",
                                    descriptor.name,
                                    port.name,
                                    port.kind.name()
                                ))
                            })?,
                    );
                }
                None if port.optional => {}
                None => {
                    return Err(NodeError::InvalidInput(format!("missing {}", port.name)));
                }
            }
        }
        let Self { op, outputs, .. } = self;
        let Some(op) = op else {
            return Ok(());
        };
        let mut placeholders = [(); MAX_PORTS];
        let mut values: [&mut dyn Any; MAX_PORTS] = placeholders
            .each_mut()
            .map(|placeholder| placeholder as &mut dyn Any);
        for (slot, value) in outputs.iter_mut().zip(values.iter_mut()) {
            *value = slot.prepare()?;
        }
        let input_count = descriptor.inputs.len();
        let output_count = descriptor.outputs.len();
        op.apply(
            &OpInputs::new(&inputs[..input_count]),
            &mut OpOutputs::new(&mut values[..output_count]),
        )
        .map_err(node_error)?;
        for (port, slot) in descriptor.outputs.iter().zip(outputs.iter_mut()) {
            slot.push(io, port.name, &context);
        }
        Ok(())
    }
}

/// The handler of a catalog node: runs `descriptor`'s op with the node's
/// state.
pub(crate) fn run(
    descriptor: &'static OpDescriptor,
    _node: &RuntimeNode,
    ctx: &ExecutionContext,
    io: &mut NodeIo,
) -> Result<(), NodeError> {
    // `CatalogOp` is `Send`; the mutex makes the state `Sync` for the slot.
    let mut state = ctx
        .state
        .take_node_state::<Mutex<NodeState>>(&ctx.node_id)
        .unwrap_or_else(|| Mutex::new(NodeState::new(descriptor)));
    let result = match state.get_mut() {
        Ok(state) => state.run(descriptor, io),
        Err(_) => Err(NodeError::Handler(format!(
            "{}: node state poisoned",
            descriptor.name
        ))),
    };
    ctx.state.set_node_state(&ctx.node_id, state);
    result
}
