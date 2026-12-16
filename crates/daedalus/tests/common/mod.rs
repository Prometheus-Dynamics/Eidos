//! Frames, a graph runner and the stage chain called directly, shared by
//! the graph tests.
#![allow(dead_code)]

#[allow(unsafe_code)]
pub mod alloc;
pub mod samples;

use std::collections::BTreeMap;
use std::path::Path;

use daedalus::host::HostValue;
use daedalus::layers::graph::{
    EdgeDoc, EdgePolicyDoc, GraphBody, HostInputPolicy, Lit, LitField, NodeDoc, NodeKindDoc,
    PortRefDoc,
};
use daedalus::prelude::{Config, LoadOptions, LoadedHost, Registry, plan};
use daedalus_cpu::CpuBackend;
use daedalus_types::Typed;
use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoMaskPrep, ArucoMaskPrepArgs, ArucoQuads, BitGrid,
    CandidateQuadFinder, CandidateQuadFinderArgs, CompactRunImage, CornerRefineCornersArgs,
    CornerRefiner, DecodeSubpixelQuadsArgs, MarkerValidateSubpixelArgs, MarkerValidator,
    QuadDetectionDecoder, RefinedCorners, RejectedMarker, ValidatedDetections, dictionary,
};
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, FrameLeaseCompat, MaskFrame, MediaFormat,
    Resolution, allocate_host_frame, frame_from_visible_bytes,
};
use eidos_daedalus::aruco::{
    DecodeConfig, MaskPrepConfig, QuadConfig, RefineConfig, ValidateConfig, rescale_quads_to_frame,
    subpixel_quads_to_frame,
};
use eidos_daedalus::frames::StyxFrame;
use eidos_daedalus::templates::{MaskRoute, ports};
use eidos_daedalus::types::{
    Detections, PyramidPlacement, RefinedCorners as RefinedOutput, RejectedMarkers,
};

/// A registry with all Eidos hand-written and catalog nodes registered.
pub fn registry() -> Registry {
    let mut registry = Registry::new();
    eidos_daedalus::register(&mut registry).expect("register eidos nodes");
    registry
}

/// Plans `graph` on `CpuBackend` and loads it into a [`LoadedHost`].
pub fn compile(registry: &Registry, graph: GraphBody) -> LoadedHost {
    compile_with(registry, graph, LoadOptions::default())
}

/// [`compile`] with the host's load `options` (node metrics, for one).
#[allow(dead_code)]
pub fn compile_with(registry: &Registry, mut graph: GraphBody, options: LoadOptions) -> LoadedHost {
    use daedalus_registry::TypeRef;
    use daedalus_types::TypeExpr;

    // 1. Infer missing HostBridge output port types from the connected source node.
    let mut inferred: Vec<(usize, String, String)> = Vec::new();
    for edge in &graph.edges {
        let to_idx = edge.to.node as usize;
        let from_idx = edge.from.node as usize;
        if graph.nodes.get(to_idx).is_some_and(|n| {
            n.kind == NodeKindDoc::HostBridge && !n.port_types.contains_key(&edge.to.port)
        }) && let Some(from_node) = graph.nodes.get(from_idx)
            && let Some(entry) = registry.entry(&from_node.id)
            && let Some(port) = entry.decl.outputs.iter().find(|p| p.name == edge.from.port)
        {
            let key = match entry.port_type(port) {
                TypeRef::Key(k) => Some(k.as_str().to_owned()),
                TypeRef::Expr(TypeExpr::Scalar(s)) => Some(s.key().as_str().to_owned()),
                TypeRef::Expr(TypeExpr::Opaque(k)) => Some(k.as_str().to_owned()),
                _ => None,
            };
            if let Some(key) = key {
                inferred.push((to_idx, edge.to.port.clone(), key));
            }
        }
    }
    for (idx, port, key) in inferred {
        graph.nodes[idx].port_types.entry(port).or_insert(key);
    }

    // 2. Pack flat config-field consts into `consts["config"]` when the node takes a config struct.
    for node in &mut graph.nodes {
        if node.kind == NodeKindDoc::HostBridge {
            continue;
        }
        let Some(entry) = registry.entry(&node.id) else {
            continue;
        };
        if entry.decl.group.is_some() || !entry.decl.config.iter().any(|c| c.name == "config") {
            continue;
        }
        let mut moved = Vec::new();
        let keys: Vec<String> = node.consts.keys().cloned().collect();
        for key in keys {
            if key == "config" || entry.decl.inputs.iter().any(|p| p.name == key) {
                continue;
            }
            if let Some(value) = node.consts.remove(&key) {
                moved.push(LitField { name: key, value });
            }
        }
        if !moved.is_empty() {
            let entry = node
                .consts
                .entry("config".to_owned())
                .or_insert_with(|| Lit::Struct(Vec::new()));
            if let Lit::Struct(fields) = entry {
                fields.extend(moved);
            }
        }
    }

    let planned = plan(&graph, registry, &[&CpuBackend], &Config::default()).expect("plan graph");
    LoadedHost::load(planned, options).expect("load host")
}

/// Converts a [`HostValue`] into a graph document [`Lit`].
pub fn host_value_to_lit(value: HostValue) -> Lit {
    match value {
        HostValue::Unit => Lit::Unit,
        HostValue::Bool(v) => Lit::Bool(v),
        HostValue::Int(v) => Lit::Int(v),
        HostValue::Float(v) => Lit::Float(v),
        HostValue::Text(s) => Lit::Str(s),
        HostValue::List(items) => Lit::List(items.into_iter().map(host_value_to_lit).collect()),
        HostValue::Struct(fields) => Lit::Struct(
            fields
                .into_iter()
                .map(|(name, value)| LitField {
                    name,
                    value: host_value_to_lit(value),
                })
                .collect(),
        ),
    }
}

/// Minimal [`GraphBody`] builder with node 0 as the `HostBridge`, shared by
/// integration tests.
pub struct TestGraph {
    nodes: Vec<NodeDoc>,
    edges: Vec<EdgeDoc>,
    by_alias: BTreeMap<String, u32>,
}

impl Default for TestGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl TestGraph {
    pub fn new() -> Self {
        let mut bridge = NodeDoc::new("host");
        bridge.kind = NodeKindDoc::HostBridge;
        bridge.label = Some("host".to_owned());
        Self {
            nodes: vec![bridge],
            edges: Vec::new(),
            by_alias: BTreeMap::new(),
        }
    }

    pub fn host_input(&mut self, name: &str, type_key: &str, held: bool) -> &mut Self {
        let bridge = &mut self.nodes[0];
        bridge
            .port_types
            .entry(name.to_owned())
            .or_insert_with(|| type_key.to_owned());
        if held {
            bridge
                .host_inputs
                .insert(name.to_owned(), HostInputPolicy::Held);
        }
        self
    }

    pub fn host_input_typed<T: Typed>(&mut self, name: &str, held: bool) -> &mut Self {
        self.host_input(name, T::KEY.as_str(), held)
    }

    pub fn host_frame_input(&mut self, name: &str, held: bool) -> &mut Self {
        self.host_input(name, eidos_daedalus::types::FRAME_TYPE_KEY, held)
    }

    pub fn add_node(&mut self, id: &str, alias: &str) -> u32 {
        let idx = self.nodes.len() as u32;
        let mut node = NodeDoc::new(id);
        node.label = Some(alias.to_owned());
        self.nodes.push(node);
        self.by_alias.insert(alias.to_owned(), idx);
        idx
    }

    pub fn idx(&self, alias: &str) -> u32 {
        self.by_alias[alias]
    }

    pub fn set_const(&mut self, alias: &str, port: &str, value: Lit) -> &mut Self {
        let idx = self.idx(alias) as usize;
        self.nodes[idx].consts.insert(port.to_owned(), value);
        self
    }

    pub fn set_const_host(&mut self, alias: &str, port: &str, value: HostValue) -> &mut Self {
        self.set_const(alias, port, host_value_to_lit(value))
    }

    pub fn edge(&mut self, from: u32, from_port: &str, to: u32, to_port: &str) -> &mut Self {
        self.edges.push(EdgeDoc {
            from: PortRefDoc {
                node: from,
                port: from_port.to_owned(),
            },
            to: PortRefDoc {
                node: to,
                port: to_port.to_owned(),
            },
            policy: EdgePolicyDoc::default(),
        });
        self
    }

    pub fn connect(
        &mut self,
        from_alias: &str,
        from_port: &str,
        to_alias: &str,
        to_port: &str,
    ) -> &mut Self {
        let from = self.idx(from_alias);
        let to = self.idx(to_alias);
        self.edge(from, from_port, to, to_port)
    }

    #[allow(clippy::wrong_self_convention)]
    pub fn from_host(&mut self, host_port: &str, to_alias: &str, to_port: &str) -> &mut Self {
        let to = self.idx(to_alias);
        self.edge(0, host_port, to, to_port)
    }

    #[allow(clippy::wrong_self_convention)]
    pub fn to_host(&mut self, from_alias: &str, from_port: &str, host_port: &str) -> &mut Self {
        let from = self.idx(from_alias);
        self.edge(from, from_port, 0, host_port)
    }

    pub fn build(self) -> GraphBody {
        GraphBody {
            nodes: self.nodes,
            edges: self.edges,
            groups: Vec::new(),
        }
    }
}

/// Runs `work` on every item (with its index) on up to eight threads.
pub fn for_each_parallel<T: Sync>(items: &[T], work: impl Fn(usize, &T) + Sync) {
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(8);
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(item) = items.get(index) else { break };
                    work(index, item);
                }
            });
        }
    });
}

/// What one frame produced.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Output {
    pub detections: ArucoDetections,
    pub rejected: Vec<RejectedMarker>,
    pub refined: RefinedCorners,
}

/// `frame` as a `styx:frame` value: one more share of its lease, nothing
/// copied.
pub fn styx_frame(frame: &FrameLease) -> StyxFrame {
    eidos_daedalus::frames::styx_frame(frame.share()).expect("frame value")
}

/// Feeds `frame` into the host's input `port` as a `styx:frame` value (one
/// more share of its lease, nothing copied).
pub fn feed_frame(host: &mut daedalus::host::Host<'_>, port: &str, frame: &FrameLease) {
    host.feed_foreign(port, styx_frame(frame).into_handle())
        .expect("feed frame");
}

/// Feeds `frame`, steps once and takes the detector outputs.
pub fn run_graph(host: &mut LoadedHost, frame: &FrameLease) -> Output {
    feed_frame(host.host(), ports::FRAME, frame);
    let report = host.step().expect("tick");
    assert_eq!(report.faults, 0, "graph step faulted: {report:?}");
    let mut output = Output::default();
    if let Ok(Some(det)) = host.host().take::<Detections>(ports::DETECTIONS) {
        output.detections = det.detections;
    }
    if let Ok(Some(rej)) = host.host().take::<RejectedMarkers>(ports::REJECTED) {
        output.rejected = rej.items;
    }
    if let Ok(Some(refined)) = host.host().take::<RefinedOutput>(ports::REFINED_CORNERS) {
        output.refined = refined.corners;
    }
    output
}

/// The ArUco stages called directly, in the order the detector graph runs
/// them: mask prep and quads on `level`, quads rescaled with sub-pixel
/// corners, decode with its validation off, the validation stage and
/// refinement, all on the sub-pixel corners.
pub struct DirectChain {
    prep: ArucoMaskPrep,
    finder: CandidateQuadFinder,
    decoder: QuadDetectionDecoder,
    validator: MarkerValidator,
    refiner: CornerRefiner,
    mask: Option<MaskFrame>,
    runs: CompactRunImage,
    quads: ArucoQuads,
    subpixel: RefinedCorners,
    decoded: ArucoDetections,
    decoded_corners: RefinedCorners,
    validated: ValidatedDetections,
    kept_corners: RefinedCorners,
    refined: RefinedCorners,
}

impl DirectChain {
    pub fn new(kind: ArucoDictionaryKind) -> Self {
        let dict = dictionary(kind);
        let decode = DecodeConfig {
            validate: false,
            ..DecodeConfig::default()
        };
        Self {
            prep: ArucoMaskPrep::new(MaskPrepConfig::default().stage_config()),
            finder: CandidateQuadFinder::new(QuadConfig::default().stage_config()),
            decoder: QuadDetectionDecoder::new_with_policy(
                dict,
                dict.max_correction_bits,
                decode.policy(),
            ),
            validator: MarkerValidator::new(dict, ValidateConfig::default().gates()),
            refiner: CornerRefiner::new(RefineConfig::default().stage_config()),
            mask: None,
            runs: CompactRunImage::default(),
            quads: ArucoQuads::default(),
            subpixel: RefinedCorners::default(),
            decoded: ArucoDetections::default(),
            decoded_corners: RefinedCorners::default(),
            validated: ValidatedDetections::default(),
            kept_corners: RefinedCorners::default(),
            refined: RefinedCorners::default(),
        }
    }

    /// Runs the chain on `frame`, thresholding `plane` (a pyramid level of
    /// it, or the frame itself).
    pub fn run(&mut self, frame: &FrameLease, plane: &FrameLease, route: MaskRoute) -> Output {
        let (frame_width, frame_height) = size(frame);
        let (width, height) = size(plane);
        let placement = PyramidPlacement {
            level: 0,
            width,
            height,
            frame_width,
            frame_height,
            ..PyramidPlacement::default()
        };
        match route {
            MaskRoute::Mask => {
                let needs_mask = self
                    .mask
                    .as_ref()
                    .is_none_or(|mask| size(mask.as_frame()) != (width, height));
                if needs_mask {
                    self.mask = Some(eidos_frame::allocate_mask(width, height).expect("mask"));
                }
                let mask = self.mask.as_mut().expect("mask");
                self.prep
                    .apply(ArucoMaskPrepArgs {
                        src: plane.into(),
                        dst: mask,
                    })
                    .expect("mask prep");
                let (found, _) = self
                    .finder
                    .apply(CandidateQuadFinderArgs { mask })
                    .expect("quads");
                self.quads.items.clone_from(&found.items);
            }
            MaskRoute::Runs => {
                self.prep
                    .apply_runs_into(plane.into(), &mut self.runs)
                    .expect("runs prep");
                self.finder
                    .apply_runs_into(&self.runs, &mut self.quads)
                    .expect("run quads");
            }
        }
        subpixel_quads_to_frame(&self.quads, &placement, true, &mut self.subpixel);
        rescale_quads_to_frame(&mut self.quads, &placement);
        self.decoder
            .apply_subpixel_into(
                DecodeSubpixelQuadsArgs {
                    frame: frame.into(),
                    quads: &self.subpixel,
                },
                &mut self.decoded,
                &mut self.decoded_corners,
            )
            .expect("decode");
        self.validator
            .apply_subpixel_into(
                MarkerValidateSubpixelArgs {
                    frame: frame.into(),
                    detections: &self.decoded,
                    corners: &self.decoded_corners,
                },
                &mut self.validated,
                &mut self.kept_corners,
            )
            .expect("validate");
        self.refiner
            .apply_corners_into(
                CornerRefineCornersArgs {
                    frame: frame.into(),
                    corners: &self.kept_corners,
                },
                &mut self.refined,
            )
            .expect("refine");
        Output {
            detections: self.validated.kept.clone(),
            rejected: self.validated.rejected.clone(),
            refined: self.refined.clone(),
        }
    }
}

pub fn size(frame: &FrameLease) -> (u32, u32) {
    let resolution = frame.format().resolution;
    (resolution.width.get(), resolution.height.get())
}

fn r8_format(width: u32, height: u32) -> MediaFormat {
    MediaFormat::new(
        FourCc::R8,
        Resolution::new(width, height).expect("non-zero resolution"),
        ColorSpace::Unknown,
        ColorRange::Full,
    )
}

/// A textured frame with a row of markers of `kind`, shifted by `shift`
/// pixels so frames differ, and dark blobs so the background has
/// components to trace.
pub fn marker_scene(
    kind: ArucoDictionaryKind,
    ids: &[u32],
    width: u32,
    height: u32,
    shift: usize,
    timestamp: u64,
) -> FrameLease {
    let dict = dictionary(kind);
    let cells = usize::from(dict.marker_size) + 2;
    let mut frame = allocate_host_frame(r8_format(width, height), timestamp, None, None)
        .expect("allocate marker scene frame");
    let cell = (width as usize / (ids.len() * (cells + 3))).clamp(4, 12);
    let markers: Vec<(BitGrid, usize, usize)> = ids
        .iter()
        .enumerate()
        .map(|(index, id)| {
            let grid = BitGrid::from_marker(dict, *id, 0).expect("marker grid");
            let x = cell * 2 + shift + index * cell * (cells + 3);
            (grid, x, cell * 3 + shift / 2)
        })
        .collect();
    let mut state = 0x9e37_79b9_7f4a_7c15u64 ^ timestamp;
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..width as usize].iter_mut().enumerate() {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let noise = (state >> 59) as u8;
                let blob = (x / 9 + y / 7) % 5 == 0 && (x % 9) < 4 && (y % 7) < 3;
                *value = if blob { 40 + noise } else { 170 + noise };
                for (grid, left, top) in &markers {
                    if x < *left || y < *top {
                        continue;
                    }
                    let (cx, cy) = ((x - left) / cell, (y - top) / cell);
                    if cx >= cells || cy >= cells {
                        continue;
                    }
                    let border = cx == 0 || cy == 0 || cx == cells - 1 || cy == cells - 1;
                    let white = !border && grid.bit(cx - 1, cy - 1);
                    *value = if white { 240 } else { 15 };
                }
            }
        });
    frame
}

/// On Styx `next`, frames carry no attached pyramid companions; mask prep
/// downscales missing levels in place (`downscale_missing = true`).
pub fn with_half_level(frame: FrameLease) -> FrameLease {
    frame
}

/// Box-downscales `frame` by 2x to match the half-size pyramid level used
/// by mask prep when `downscale_missing = true`.
pub fn half_level(frame: &FrameLease) -> FrameLease {
    eidos_frame::pyramid::box_downscale_luma(frame, 16).expect("half level")
}

/// Copies `frame`'s visible bytes into a `Vec<u8>`.
pub fn visible_bytes(frame: &FrameLease) -> Vec<u8> {
    let rows = frame.visible_rows(0).expect("visible rows");
    let mut bytes = Vec::with_capacity(rows.len() * rows.row(0).map_or(0, |r| r.data().len()));
    for y in 0..rows.len() {
        bytes.extend_from_slice(rows.row(y).expect("row").data());
    }
    bytes
}

/// Copies `frame`'s visible bytes into a [`MemoryKind::Dmabuf`] (`cpu_uncached() == true`)
/// test [`FrameLease`] to exercise Styx's B3 uncached-memory hint.
pub fn uncached(frame: &FrameLease) -> FrameLease {
    struct UncachedTestMemory(Box<[u8]>);

    // SAFETY: `self.0` stays pinned at its heap address for the lifetime of the value
    // and is read-only (`cpu_writable() == false`).
    #[allow(unsafe_code)]
    unsafe impl eidos_core::BufferMemory for UncachedTestMemory {
        fn kind(&self) -> eidos_core::MemoryKind {
            eidos_core::MemoryKind::Dmabuf
        }

        fn len(&self) -> usize {
            self.0.len()
        }

        fn cpu_ptr(&self) -> Option<std::ptr::NonNull<u8>> {
            std::ptr::NonNull::new(self.0.as_ptr().cast_mut())
        }
    }

    let bytes = visible_bytes(frame);
    let format = *frame.format();
    let layouts = eidos_core::packed_layouts(
        format.code,
        format.resolution.width.get(),
        format.resolution.height.get(),
        None,
        None,
    )
    .expect("packed layouts");
    let pool: eidos_core::FramePool<()> = eidos_core::FramePool::new(
        eidos_core::BufferSize::new(bytes.len().max(1), 0),
        vec![Box::new(UncachedTestMemory(bytes.into_boxed_slice()))
            as Box<dyn eidos_core::BufferMemory>],
    )
    .expect("uncached pool");
    let entry = eidos_core::FrameEntry::new(frame.id(), frame.timestamp_ns(), format, layouts);
    let lease = pool.acquire(entry).expect("acquire uncached");
    assert!(lease.is_cpu_uncached());
    lease
}

/// Frame `index` of a 640x400 stream with one distant, dim, oblique 16h5
/// marker (id 6, cells 2.1 x 3.8 px of 205 and 140 over a background of
/// 170, 13 x 23 px with a quiet zone of one cell).
pub fn thin_tag_scene(index: usize) -> FrameLease {
    let (width, height) = (640usize, 400usize);
    let (cell_w, cell_h) = (2.1f32, 3.8f32);
    let grid = BitGrid::from_marker(dictionary(ArucoDictionaryKind::AprilTag16h5), 6, 0)
        .expect("marker grid");
    let (left, top) = (300.0 + index as f32 / 3.0, 150.0 + index as f32 / 5.0);
    let marker = |x: f32, y: f32| -> Option<f32> {
        let cx = ((x - left) / cell_w + 1.0).floor();
        let cy = ((y - top) / cell_h + 1.0).floor();
        if !(0.0..8.0).contains(&cx) || !(0.0..8.0).contains(&cy) {
            return None;
        }
        let (cx, cy) = (cx as usize, cy as usize);
        if cx == 0 || cy == 0 || cx == 7 || cy == 7 {
            return Some(205.0);
        }
        let (cx, cy) = (cx - 1, cy - 1);
        let border = cx == 0 || cy == 0 || cx == 5 || cy == 5;
        Some(if !border && grid.bit(cx - 1, cy - 1) {
            205.0
        } else {
            140.0
        })
    };
    let mut sharp = vec![0f32; width * height];
    let mut state = 0x9e37_79b9_7f4a_7c15u64 ^ index as u64;
    for y in 0..height {
        for x in 0..width {
            let (mut sum, mut inside) = (0.0, 0);
            for sy in 0..4 {
                for sx in 0..4 {
                    let at = (
                        x as f32 + (sx as f32 + 0.5) / 4.0,
                        y as f32 + (sy as f32 + 0.5) / 4.0,
                    );
                    if let Some(value) = marker(at.0, at.1) {
                        sum += value;
                        inside += 1;
                    }
                }
            }
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let background = 170.0 + (state >> 59) as f32;
            sharp[y * width + x] = (sum + background * (16 - inside) as f32) / 16.0;
        }
    }
    let mut frame = allocate_host_frame(
        r8_format(width as u32, height as u32),
        1000 + index as u64,
        None,
        None,
    )
    .expect("allocate thin tag frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..width].iter_mut().enumerate() {
                let mut sum = 0.0;
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let xx = (x as i32 + dx).clamp(0, width as i32 - 1) as usize;
                        let yy = (y as i32 + dy).clamp(0, height as i32 - 1) as usize;
                        sum += sharp[yy * width + xx];
                    }
                }
                *value = (sum / 9.0).round() as u8;
            }
        });
    with_half_level(frame)
}

/// A committed real camera fixture (`testing/aruco16h5_webcam_cases`), a
/// binary 8-bit PGM.
pub fn webcam_case(name: &str, timestamp: u64) -> FrameLease {
    testing_pgm(&format!("aruco16h5_webcam_cases/{name}.pgm"), timestamp)
}

/// The binary PGM at `path` under `testing/` as an R8 frame stamped
/// `timestamp`.
pub fn testing_pgm(path: &str, timestamp: u64) -> FrameLease {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testing")
        .join(path);
    let bytes = std::fs::read(&path).expect("testing fixture");
    let mut fields = Vec::new();
    let mut at = 0;
    while fields.len() < 4 {
        while bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        let start = at;
        while !bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        fields.push(std::str::from_utf8(&bytes[start..at]).expect("header"));
    }
    assert_eq!(fields[0], "P5", "binary PGM");
    let width: u32 = fields[1].parse().expect("width");
    let height: u32 = fields[2].parse().expect("height");
    let pixels = &bytes[at + 1..at + 1 + (width * height) as usize];
    frame_from_visible_bytes(r8_format(width, height), timestamp, pixels).expect("pgm frame")
}
