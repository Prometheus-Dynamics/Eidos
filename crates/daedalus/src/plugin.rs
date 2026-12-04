//! Native `daedalus-loader` plugin definition (`cdylib`) exporting the full
//! Eidos node catalog:
//!
//! 1. All hand-written [`crate::STATIC_NODES`] (ArUco/AprilTag stages,
//!    `eidos:pyramid.build`, PnP, Sim(3), feature tracking, live mapping,
//!    dense mapping, camera calibration).
//! 2. Internal zero-cost copy-conversion nodes (`eidos_copy:*`).
//! 3. All four composed detector groups (`eidos:detectors.aruco`,
//!    `eidos:detectors.apriltag`, `eidos:detectors.aruco_tracked`,
//!    `eidos:detectors.apriltag_tracked`), backed inside the plugin by the
//!    same expanded stage pipelines.
//! 4. Every non-hand-written op-catalog node from all 13 Eidos op crates
//!    (`eidos:filter.*`, `eidos:mask.*`, `eidos:color.*`, `eidos:geometry.*`,
//!    `eidos:motion.*`, `eidos:features.*`, `eidos:contour.*`,
//!    `eidos:sampling.*`, `eidos:draw.*`, `eidos:calibration.*`,
//!    `eidos:io.*`, `eidos:aruco.*`), preserving full parameter metadata
//!    (`label`, `unit`, `description`, `default`, numeric `rule`) and live
//!    `patch_const` support across the `cdylib` boundary.

use std::any::Any;
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use daedalus::layers::graph::{
    EdgeDoc, GraphBody, Lit, NodeDoc, NodeKindDoc, PortRefDoc,
};
use daedalus::layers::value::Owner;
use daedalus::prelude::{Config, LoadOptions, LoadedHost, Registry, plan};
use daedalus_abi::{OwnedStep, Slot, SlotState, Slots, Step, StepCx, StepEnd, retain_foreign};
use daedalus_cpu::CpuBackend;
use daedalus_loader::export::{Ask, MadeNode, PluginDef, PortDef};
use daedalus_registry::{Fire, NodeDecl, PortDecl, SourceAt, TypeRef};
use daedalus_runner::{InsideShelf, hand_inside};
use daedalus_types::TypeKey;
use eidos_core::catalog::OpDescriptor;

use crate::catalog::kinds::{kind_spec, write_wire_to_cell};
use crate::catalog::node::{
    make_plugin_step, param_default_literal, param_port_rule, param_type_key,
};
use crate::catalog::{HAND_WRITTEN, MAX_PORTS, descriptors};
use crate::frames::StyxFrame;
use crate::types::{
    DETECTIONS_TYPE_KEY, Detections, FRAME_TYPE_KEY, REFINED_CORNERS_TYPE_KEY,
    REJECTED_MARKERS_TYPE_KEY, RefinedCorners, RejectedMarkers,
};

fn kept<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

fn leak_slice<T>(items: Vec<T>) -> &'static [T] {
    Box::leak(items.into_boxed_slice())
}

fn leak_str(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn copy_made(node: &MadeNode) -> MadeNode {
    MadeNode {
        id: node.id,
        source: node.source,
        backend: node.backend,
        inputs: node.inputs,
        outputs: node.outputs,
        make: node.make,
        data: node.data,
        decl: node.decl,
    }
}

/// Internal registry holding the static nodes, detector groups, and copy nodes,
/// used inside the plugin to execute composed detector groups identically to
/// in-process group expansion.
fn internal_group_registry() -> &'static Registry {
    static REG: OnceLock<Registry> = OnceLock::new();
    REG.get_or_init(|| {
        let mut registry = Registry::new();
        for record in crate::STATIC_NODES {
            registry
                .register(record)
                .expect("register static node in plugin group registry");
        }
        crate::aruco::register_detector_groups(&mut registry)
            .expect("register detector groups in plugin group registry");
        crate::register_copy_nodes(&mut registry)
            .expect("register copy nodes in plugin group registry");
        registry
    })
}

/// Runtime step for a composed detector group (`eidos:detectors.{aruco,apriltag,
/// aruco_tracked,apriltag_tracked}`) inside the plugin.
struct DetectorGroupStep {
    host: LoadedHost,
    node: u32,
    inner_outputs: Vec<u16>,
    det_shelf: InsideShelf<Arc<Detections>>,
    rej_shelf: InsideShelf<Arc<RejectedMarkers>>,
    ref_shelf: InsideShelf<Arc<RefinedCorners>>,
    wire_pools: [Vec<Arc<Vec<u8>>>; 3],
}

fn take_arc_output<T: Send + Sync + Default + 'static>(
    host: &mut LoadedHost,
    port: &str,
) -> Arc<T> {
    match host.host().take_value(port) {
        Ok(Some(value)) => match value.owner {
            Owner::Typed(payload) => payload
                .downcast::<T>()
                .unwrap_or_else(|_| Arc::new(T::default())),
            _ => Arc::new(T::default()),
        },
        _ => Arc::new(T::default()),
    }
}

impl OwnedStep for DetectorGroupStep {
    fn run(&mut self, slots: &mut Slots, cx: &mut StepCx) -> StepEnd {
        let all_cells = slots.as_mut_slice();
        if all_cells.is_empty() {
            cx.fault(Some(self.node), "detector group missing frame input slot");
            return StepEnd::Fault;
        }
        let (in_cells, out_cells) = all_cells.split_at_mut(1);
        let frame_cell = &in_cells[0];
        if frame_cell.state != SlotState::Full as u32 {
            cx.fault(Some(self.node), "detector group missing required input `frame`");
            return StepEnd::Fault;
        }
        let Some(shared) = retain_foreign(frame_cell) else {
            cx.fault(Some(self.node), "detector group input `frame` is not a foreign handle");
            return StepEnd::Fault;
        };
        let frame = match StyxFrame::checked(shared) {
            Ok(frame) => frame,
            Err(err) => {
                cx.detail_fmt(format_args!("frame: {err}"));
                cx.fault(Some(self.node), "detector group input `frame` is not a styx:frame");
                return StepEnd::Fault;
            }
        };
        if let Err(err) = self.host.host().feed_foreign("frame", frame.handle()) {
            cx.detail_fmt(format_args!("feed_foreign: {err:?}"));
            cx.fault(Some(self.node), "detector group failed to feed frame");
            return StepEnd::Fault;
        }
        if let Err(err) = self.host.step() {
            cx.detail_fmt(format_args!("step: {err:?}"));
            cx.fault(Some(self.node), "detector group step failed");
            return StepEnd::Fault;
        }

        let detections = take_arc_output::<Detections>(&mut self.host, "detections");
        let rejected = take_arc_output::<RejectedMarkers>(&mut self.host, "rejected");
        let refined = take_arc_output::<RefinedCorners>(&mut self.host, "refined_corners");

        // `daedalus-loader`'s `PluginBackend` compacts `writes` to wired outputs
        // in ascending port order. When all wired outputs are internal edges
        // (so `out_cells.len() == inner_outputs.len()`), `inner_outputs[slot]`
        // gives the exact declared output port for `out_cells[slot]`.
        let out_count = out_cells.len();
        let mapped_by_inner = out_count < 3 && out_count == self.inner_outputs.len();
        for (slot_idx, cell) in out_cells.iter_mut().enumerate() {
            let port_idx = if mapped_by_inner {
                usize::from(self.inner_outputs[slot_idx])
            } else {
                slot_idx
            };
            let is_inner = self.inner_outputs.contains(&(port_idx as u16));
            match port_idx {
                0 => {
                    if is_inner {
                        if hand_inside(
                            Arc::clone(&detections),
                            Some(&self.det_shelf),
                            cx,
                            slot_idx,
                            cell,
                        )
                        .is_err()
                        {
                            cx.fault(Some(self.node), "host lent no hand-over room for detections");
                            return StepEnd::Fault;
                        }
                    } else {
                        write_wire_to_cell(
                            &*detections,
                            &mut self.wire_pools[0],
                            cx,
                            slot_idx,
                            cell,
                        );
                    }
                }
                1 => {
                    if is_inner {
                        if hand_inside(
                            Arc::clone(&rejected),
                            Some(&self.rej_shelf),
                            cx,
                            slot_idx,
                            cell,
                        )
                        .is_err()
                        {
                            cx.fault(Some(self.node), "host lent no hand-over room for rejected");
                            return StepEnd::Fault;
                        }
                    } else {
                        write_wire_to_cell(
                            &*rejected,
                            &mut self.wire_pools[1],
                            cx,
                            slot_idx,
                            cell,
                        );
                    }
                }
                2 => {
                    if is_inner {
                        if hand_inside(
                            Arc::clone(&refined),
                            Some(&self.ref_shelf),
                            cx,
                            slot_idx,
                            cell,
                        )
                        .is_err()
                        {
                            cx.fault(
                                Some(self.node),
                                "host lent no hand-over room for refined_corners",
                            );
                            return StepEnd::Fault;
                        }
                    } else {
                        write_wire_to_cell(&*refined, &mut self.wire_pools[2], cx, slot_idx, cell);
                    }
                }
                _ => {}
            }
        }

        StepEnd::Done
    }
}

fn make_detector_group(
    data: &'static (dyn Any + Send + Sync),
    ask: &Ask<'_>,
) -> Result<Step, String> {
    let group_id = *data
        .downcast_ref::<&'static str>()
        .ok_or("expected detector group id")?;

    let mut consts = BTreeMap::new();
    for (port, bytes) in ask.consts {
        let value = daedalus_made::lit_from_bytes(bytes).map_err(|error| {
            format!("the constant for port `{port}` of {group_id} can't be read: {error}")
        })?;
        if *port == "config"
            && let Lit::Struct(fields) = value
        {
            for field in fields {
                consts.insert(field.name, field.value);
            }
        } else {
            consts.insert((*port).to_owned(), value);
        }
    }

    let mut host_in = NodeDoc::new("host.in");
    host_in.kind = NodeKindDoc::HostBridge;
    host_in.label = Some("host_in".to_owned());
    host_in
        .port_types
        .insert("frame".to_owned(), FRAME_TYPE_KEY.to_owned());

    let mut group_node = NodeDoc::new(group_id);
    group_node.label = Some("detector".to_owned());
    group_node.consts = consts;

    let mut host_out = NodeDoc::new("host.out");
    host_out.kind = NodeKindDoc::HostBridge;
    host_out.label = Some("host_out".to_owned());
    host_out
        .port_types
        .insert("detections".to_owned(), DETECTIONS_TYPE_KEY.to_owned());
    host_out
        .port_types
        .insert("rejected".to_owned(), REJECTED_MARKERS_TYPE_KEY.to_owned());
    host_out.port_types.insert(
        "refined_corners".to_owned(),
        REFINED_CORNERS_TYPE_KEY.to_owned(),
    );

    let edge = |from_node, from_port: &str, to_node, to_port: &str| EdgeDoc {
        from: PortRefDoc {
            node: from_node,
            port: from_port.to_owned(),
        },
        to: PortRefDoc {
            node: to_node,
            port: to_port.to_owned(),
        },
        policy: Default::default(),
    };

    let graph = GraphBody {
        nodes: vec![host_in, group_node, host_out],
        edges: vec![
            edge(0, "frame", 1, "frame"),
            edge(1, "detections", 2, "detections"),
            edge(1, "rejected", 2, "rejected"),
            edge(1, "refined_corners", 2, "refined_corners"),
        ],
        groups: Vec::new(),
    };

    let planned = plan(&graph, internal_group_registry(), &[&CpuBackend], &Config::default())
        .map_err(|err| format!("{group_id}: failed to plan detector group: {err}"))?;
    let host = LoadedHost::load(planned, LoadOptions::default())
        .map_err(|err| format!("{group_id}: failed to load detector group: {err}"))?;

    Ok(Step::boxed(DetectorGroupStep {
        host,
        node: ask.position,
        inner_outputs: ask.inner_outputs.to_vec(),
        det_shelf: InsideShelf::default(),
        rej_shelf: InsideShelf::default(),
        ref_shelf: InsideShelf::default(),
        wire_pools: [Vec::new(), Vec::new(), Vec::new()],
    }))
}

fn make_catalog_node(
    data: &'static (dyn Any + Send + Sync),
    ask: &Ask<'_>,
) -> Result<Step, String> {
    let descriptor = *data
        .downcast_ref::<&'static OpDescriptor>()
        .ok_or("expected catalog op descriptor")?;
    make_plugin_step(descriptor, ask)
}

fn port_defs_from_decls(ports: &[PortDecl], node: &str, side: &str) -> Result<&'static [PortDef], String> {
    let mut out = Vec::with_capacity(ports.len());
    for port in ports {
        let TypeRef::Key(key) = &port.ty else {
            return Err(format!(
                "node `{node}` can't be exported: its {side} `{}` has no type key",
                port.name
            ));
        };
        out.push(PortDef {
            name: port.name,
            key: leak_str(key.as_str().to_owned()),
            optional: port.optional,
            copy_refused: false,
        });
    }
    Ok(leak_slice(out))
}

fn build_catalog_made_node(descriptor: &'static OpDescriptor) -> Result<MadeNode, String> {
    if descriptor.inputs.len() > MAX_PORTS || descriptor.outputs.len() > MAX_PORTS {
        return Err(format!(
            "catalog op `{}` exceeds MAX_PORTS ({MAX_PORTS})",
            descriptor.name
        ));
    }
    let id = leak_str(format!("{}:{}", crate::PLUGIN_ID, descriptor.name));

    let total_inputs = descriptor.inputs.len() + descriptor.params.len();
    let mut input_ports = Vec::with_capacity(total_inputs);
    let mut input_decls = Vec::with_capacity(total_inputs);
    for port in descriptor.inputs {
        let spec = kind_spec(port.kind);
        input_ports.push(PortDef {
            name: port.name,
            key: spec.key,
            optional: port.optional,
            copy_refused: false,
        });
        let mut decl = PortDecl::new(port.name, TypeRef::Key(TypeKey::new(spec.key)));
        decl.optional = port.optional;
        input_decls.push(decl);
    }
    for param in descriptor.params {
        let key = param_type_key(param);
        let key_str = leak_str(key.as_str().to_owned());
        input_ports.push(PortDef {
            name: param.name,
            key: key_str,
            optional: true,
            copy_refused: false,
        });
        let mut decl = PortDecl::new(param.name, TypeRef::Key(key));
        decl.optional = true;
        decl.label = param.label;
        decl.unit = param.unit;
        decl.description = param.summary;
        decl.default = Some(param_default_literal(param));
        decl.rule = param_port_rule(param);
        input_decls.push(decl);
    }

    let mut output_ports = Vec::with_capacity(descriptor.outputs.len());
    let mut output_decls = Vec::with_capacity(descriptor.outputs.len());
    for port in descriptor.outputs {
        let spec = kind_spec(port.kind);
        output_ports.push(PortDef {
            name: port.name,
            key: spec.key,
            optional: false,
            copy_refused: false,
        });
        output_decls.push(PortDecl::new(
            port.name,
            TypeRef::Key(TypeKey::new(spec.key)),
        ));
    }

    let decl: &'static NodeDecl = kept(NodeDecl {
        id,
        at: SourceAt(concat!(file!(), ":", line!())),
        summary: descriptor.summary,
        description: descriptor.summary,
        inputs: leak_slice(input_decls),
        outputs: leak_slice(output_decls),
        config: &[],
        fanin: &[],
        fire: Fire::All,
        reusable: false,
        shareable: false,
        conversion: None,
        group: None,
        metrics: &[],
        provider: daedalus_registry::provider!(),
    });
    daedalus_loader::decl::write_decl(decl)
        .map_err(|why| format!("node `{id}` can't be exported: {why}"))?;

    Ok(MadeNode {
        id,
        source: crate::PLUGIN_ID,
        backend: crate::PLUGIN_ID,
        inputs: leak_slice(input_ports),
        outputs: leak_slice(output_ports),
        make: make_catalog_node,
        data: kept(descriptor),
        decl: Some(decl),
    })
}

fn build_definition() -> Result<&'static PluginDef, String> {
    let static_def = daedalus_cpu_plugin::definition(crate::PLUGIN_ID, crate::STATIC_NODES)?;
    let copy_def = daedalus_cpu_plugin::definition(crate::PLUGIN_ID, crate::COPY_NODES)?;
    let groups = crate::aruco::detector_group_records();

    let mut made = Vec::with_capacity(
        static_def.made.len() + copy_def.made.len() + groups.len() + 160,
    );
    made.extend(static_def.made.iter().map(copy_made));
    made.extend(copy_def.made.iter().map(copy_made));

    for record in groups {
        daedalus_loader::decl::write_decl(record.decl)
            .map_err(|why| format!("node `{}` can't be exported: {why}", record.decl.id))?;
        made.push(MadeNode {
            id: record.decl.id,
            source: crate::PLUGIN_ID,
            backend: crate::PLUGIN_ID,
            inputs: port_defs_from_decls(record.decl.inputs, record.decl.id, "input")?,
            outputs: port_defs_from_decls(record.decl.outputs, record.decl.id, "output")?,
            make: make_detector_group,
            data: kept(record.decl.id),
            decl: Some(record.decl),
        });
    }

    for descriptor in descriptors() {
        if HAND_WRITTEN.contains(&descriptor.name) {
            continue;
        }
        made.push(build_catalog_made_node(descriptor)?);
    }

    let mut foreign_types: Vec<&'static str> = Vec::new();
    for key in static_def
        .foreign_types
        .iter()
        .chain(copy_def.foreign_types.iter())
        .copied()
        .chain(std::iter::once(FRAME_TYPE_KEY))
    {
        if !foreign_types.contains(&key) {
            foreign_types.push(key);
        }
    }

    let backends: &'static [&'static str] = kept([crate::PLUGIN_ID]);
    Ok(kept(PluginDef {
        name: crate::PLUGIN_ID,
        backends,
        nodes: &[],
        made: leak_slice(made),
        codecs: &[],
        produce: None,
        foreign_types: leak_slice(foreign_types),
    }))
}

/// Returns the cached [`PluginDef`] exporting every Eidos node (hand-written
/// stages, copy conversions, detector groups, and all op-catalog nodes).
pub fn definition() -> Result<&'static PluginDef, &'static str> {
    static DEF: OnceLock<Result<&'static PluginDef, &'static str>> = OnceLock::new();
    *DEF.get_or_init(|| build_definition().map_err(leak_str))
}

// Compile-time check that `DetectorGroupStep` is `Send` (required by `OwnedStep`).
const _: fn() = || {
    fn assert_send<T: Send>() {}
    assert_send::<DetectorGroupStep>();
    let _ = size_of::<Slot>();
};
