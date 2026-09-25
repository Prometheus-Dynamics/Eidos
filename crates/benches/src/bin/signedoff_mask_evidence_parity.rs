#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use eidos_mask::{
    SignedOffDimEvidence, SignedOffDimMaskArgs, SignedOffDimMaskBuilder, SignedOffDimMaskScratch,
};
use sha2::{Digest, Sha256};

#[allow(clippy::type_complexity)]
const EVIDENCE_STAGES: &[(&str, fn(&SignedOffDimEvidence) -> &[u8])] = &[
    ("evidence_sau20_closed", |e| &e.sau20_closed),
    ("evidence_sau6_closed", |e| &e.sau6_closed),
    ("evidence_wolf12_closed", |e| &e.wolf12_closed),
    ("evidence_dark", |e| &e.dark),
    ("evidence_cell", |e| &e.cell),
    ("evidence_grad8", |e| &e.grad8),
    ("evidence_grad10", |e| &e.grad10),
    ("evidence_abs5", |e| &e.abs5),
    ("evidence_abs6", |e| &e.abs6),
    ("evidence_tb7", |e| &e.tb7),
    ("evidence_tb9", |e| &e.tb9),
    ("evidence_edge12", |e| &e.edge12),
];

#[derive(Clone, Debug)]
struct Case {
    label: String,
    width: usize,
    height: usize,
    gray_path: PathBuf,
}

#[derive(Clone, Debug)]
struct Args {
    manifest: PathBuf,
    input_dir: PathBuf,
    stage_hashes: PathBuf,
    ids: Option<BTreeSet<String>>,
    output_dir: Option<PathBuf>,
    oracle_input_dir: Option<PathBuf>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    let expected = load_stage_hashes(&args.stage_hashes)?;
    let cases = load_cases(&args)?;
    let mut scratch = SignedOffDimMaskScratch::default();
    let mut evidence = SignedOffDimEvidence::default();
    let mut support_dark_grad_abs = Vec::new();
    let mut marker_core = Vec::new();
    let mut sau20_box = Vec::new();
    let mut sau6_box = Vec::new();
    let mut cell_b16_d12 = Vec::new();
    let mut raw_evidence = Vec::new();
    let mut support_g8 = Vec::new();
    let mut wolf20_grow = Vec::new();
    let mut sau20_tail_rescue = Vec::new();
    let mut wolf_box_seed_guarded = Vec::new();
    let mut wolf_box_shadowclip = Vec::new();
    let mut current_source = Vec::new();
    let mut current_noisemid = Vec::new();
    let mut current_gated = Vec::new();
    let mut current_cleaned = Vec::new();
    let mut current_sparse = Vec::new();
    let mut current_strip = Vec::new();
    let mut current_strip_edge = Vec::new();
    let mut current_large_split = Vec::new();
    let mut current_small_nonedge = Vec::new();
    let mut current_m8_split = Vec::new();
    let mut current_m8_clean = Vec::new();
    let mut current_anchored = Vec::new();
    let mut current_touch_split_b10 = Vec::new();
    let mut current_two_stage_border_split = Vec::new();
    let mut current_support_touch_split = Vec::new();
    let mut current_delta_hybrid = Vec::new();
    let mut current_delta_hybrid_elongated = Vec::new();
    let mut current_edge_repair_source = Vec::new();
    let mut current_edge_repaired = Vec::new();
    let mut current_dark_grad_refined = Vec::new();
    let mut current_mild_source = Vec::new();
    let mut current_dark_grad_mild = Vec::new();
    let mut current_mild_support = Vec::new();
    let mut current_final_touch_split = Vec::new();
    let mut current_low_dark_grad_fill = Vec::new();
    let mut current_edge_fill = Vec::new();
    let mut current_strip_fill = Vec::new();
    let mut current_final = Vec::new();
    let mut current_core_small = Vec::new();
    let mut current_core = Vec::new();
    let mut tight_core_small = Vec::new();
    let mut tight_core = Vec::new();
    let mut anchor_tightened = Vec::new();
    let mut anchor_repaired = Vec::new();
    let mut anchor_pruned = Vec::new();
    let mut anchor_anchorbox = Vec::new();
    let mut anchor_seedgrow_r14 = Vec::new();
    let mut mismatches = 0usize;
    let mut checked = 0usize;

    for case in cases {
        let input_path = args
            .oracle_input_dir
            .as_deref()
            .map(|dir| dir.join(format!("{}.png", case.label)))
            .unwrap_or_else(|| case.gray_path.clone());
        let raw = read_image_luma(&input_path, case.width, case.height)?;
        SignedOffDimMaskBuilder::build_evidence(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &mut evidence,
        )?;
        SignedOffDimMaskBuilder::build_support_dark_grad_abs(
            &evidence,
            &mut support_dark_grad_abs,
        )?;
        SignedOffDimMaskBuilder::build_marker_core(&evidence, &mut marker_core)?;
        SignedOffDimMaskBuilder::build_initial_current_boxes(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &mut sau20_box,
            &mut sau6_box,
        )?;
        SignedOffDimMaskBuilder::build_current_initial_masks(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &mut cell_b16_d12,
            &mut raw_evidence,
            &mut support_g8,
        )?;
        SignedOffDimMaskBuilder::build_current_wolf20_grow(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &mut wolf20_grow,
        )?;
        SignedOffDimMaskBuilder::build_current_sau20_tail_rescue(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &sau20_box,
            &wolf20_grow,
            &mut sau20_tail_rescue,
        )?;
        SignedOffDimMaskBuilder::build_current_wolf_box_seed_guarded(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &mut wolf_box_seed_guarded,
        )?;
        SignedOffDimMaskBuilder::build_current_wolf_box_shadowclip(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &wolf_box_seed_guarded,
            &raw_evidence,
            &mut wolf_box_shadowclip,
        )?;
        SignedOffDimMaskBuilder::build_current_source_gated_cleaned(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &wolf_box_shadowclip,
            &cell_b16_d12,
            &support_g8,
            &sau20_tail_rescue,
            &sau6_box,
            &mut current_source,
            &mut current_noisemid,
            &mut current_gated,
            &mut current_cleaned,
        )?;
        SignedOffDimMaskBuilder::build_current_sparse_and_strip(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &current_cleaned,
            &mut current_sparse,
            &mut current_strip,
            &mut current_strip_edge,
        )?;
        SignedOffDimMaskBuilder::build_current_large_split(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &current_strip_edge,
            &support_g8,
            &mut current_large_split,
        )?;
        SignedOffDimMaskBuilder::build_current_small_nonedge(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &current_large_split,
            &support_g8,
            &mut current_small_nonedge,
        )?;
        SignedOffDimMaskBuilder::build_current_m8_split_clean(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &current_small_nonedge,
            &mut current_m8_split,
            &mut current_m8_clean,
        )?;
        SignedOffDimMaskBuilder::build_current_anchored(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &current_m8_clean,
            &mut current_anchored,
        )?;
        SignedOffDimMaskBuilder::build_current_touch_splits(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &current_anchored,
            &support_g8,
            &mut current_touch_split_b10,
            &mut current_two_stage_border_split,
            &mut current_support_touch_split,
        )?;
        SignedOffDimMaskBuilder::build_current_delta_hybrid(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &current_two_stage_border_split,
            &current_support_touch_split,
            &mut current_delta_hybrid,
            &mut current_delta_hybrid_elongated,
        )?;
        SignedOffDimMaskBuilder::build_current_edge_repaired(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &current_delta_hybrid_elongated,
            &mut current_edge_repair_source,
            &mut current_edge_repaired,
        )?;
        SignedOffDimMaskBuilder::build_current_refined_and_mild(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &current_edge_repaired,
            &current_edge_repair_source,
            &mut current_dark_grad_refined,
            &mut current_mild_source,
            &mut current_dark_grad_mild,
        )?;
        SignedOffDimMaskBuilder::build_current_final(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &current_dark_grad_mild,
            &mut current_mild_support,
            &mut current_final_touch_split,
            &mut current_low_dark_grad_fill,
            &mut current_edge_fill,
            &mut current_strip_fill,
            &mut current_final,
        )?;
        SignedOffDimMaskBuilder::build_core_from_current_final(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &current_final,
            &mut current_core_small,
            &mut current_core,
        )?;
        SignedOffDimMaskBuilder::build_current_core_with_options(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            0.30,
            0.18,
            &mut tight_core_small,
            &mut tight_core,
        )?;
        SignedOffDimMaskBuilder::selective_tight_component_replacement(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &current_core,
            &tight_core,
            &mut anchor_tightened,
        )?;
        SignedOffDimMaskBuilder::elongated_repair_soft_body(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &anchor_tightened,
            &mut anchor_repaired,
        )?;
        SignedOffDimMaskBuilder::prune_low_marker_support_components(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &anchor_repaired,
            &mut anchor_pruned,
        )?;
        SignedOffDimMaskBuilder::large_anchor_box_replace(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &anchor_pruned,
            &mut anchor_anchorbox,
        )?;
        SignedOffDimMaskBuilder::anchorbox_seed_grow_replace_r14(
            SignedOffDimMaskArgs {
                luma: &raw,
                width: case.width,
                height: case.height,
            },
            &mut scratch,
            &evidence,
            &anchor_pruned,
            &mut anchor_seedgrow_r14,
        )?;
        for (stage, getter) in EVIDENCE_STAGES {
            let Some(want) = expected.get(&(case.label.clone(), (*stage).to_owned())) else {
                return Err(format!("missing oracle hash for {} {stage}", case.label).into());
            };
            let got = sha256_hex(getter(&evidence));
            checked += 1;
            if got != *want {
                mismatches += 1;
                println!(
                    "MISMATCH label={} stage={} got={} want={}",
                    case.label, stage, got, want
                );
            }
            if let Some(output_dir) = args.output_dir.as_deref() {
                let dir = output_dir.join(&case.label);
                fs::create_dir_all(&dir)?;
                write_pgm(
                    &dir.join(format!("{stage}.pgm")),
                    case.width,
                    case.height,
                    getter(&evidence),
                )?;
            }
        }
        let support_stage = "support_dark_grad_abs";
        let Some(want) = expected.get(&(case.label.clone(), support_stage.to_owned())) else {
            return Err(format!("missing oracle hash for {} {support_stage}", case.label).into());
        };
        let got = sha256_hex(&support_dark_grad_abs);
        checked += 1;
        if got != *want {
            mismatches += 1;
            println!(
                "MISMATCH label={} stage={} got={} want={}",
                case.label, support_stage, got, want
            );
        }
        if let Some(output_dir) = args.output_dir.as_deref() {
            let dir = output_dir.join(&case.label);
            fs::create_dir_all(&dir)?;
            write_pgm(
                &dir.join(format!("{support_stage}.pgm")),
                case.width,
                case.height,
                &support_dark_grad_abs,
            )?;
        }
        let marker_stage = "marker_core";
        let Some(want) = expected.get(&(case.label.clone(), marker_stage.to_owned())) else {
            return Err(format!("missing oracle hash for {} {marker_stage}", case.label).into());
        };
        let got = sha256_hex(&marker_core);
        checked += 1;
        if got != *want {
            mismatches += 1;
            println!(
                "MISMATCH label={} stage={} got={} want={}",
                case.label, marker_stage, got, want
            );
        }
        if let Some(output_dir) = args.output_dir.as_deref() {
            let dir = output_dir.join(&case.label);
            fs::create_dir_all(&dir)?;
            write_pgm(
                &dir.join(format!("{marker_stage}.pgm")),
                case.width,
                case.height,
                &marker_core,
            )?;
        }
        for (stage, bytes) in [
            ("current_sau20_box", sau20_box.as_slice()),
            ("current_sau6_box", sau6_box.as_slice()),
            ("current_cell_b16_d12", cell_b16_d12.as_slice()),
            ("current_raw_evidence", raw_evidence.as_slice()),
            ("current_support_g8", support_g8.as_slice()),
            (
                "current_wolf_box_seed_guarded",
                wolf_box_seed_guarded.as_slice(),
            ),
            (
                "current_wolf_box_shadowclip",
                wolf_box_shadowclip.as_slice(),
            ),
            ("current_source", current_source.as_slice()),
            ("current_noisemid", current_noisemid.as_slice()),
            ("current_gated", current_gated.as_slice()),
            ("current_cleaned", current_cleaned.as_slice()),
            ("current_sparse", current_sparse.as_slice()),
            ("current_strip", current_strip.as_slice()),
            ("current_strip_edge", current_strip_edge.as_slice()),
            ("current_large_split", current_large_split.as_slice()),
            ("current_small_nonedge", current_small_nonedge.as_slice()),
            ("current_m8_split", current_m8_split.as_slice()),
            ("current_m8_clean", current_m8_clean.as_slice()),
            ("current_anchored", current_anchored.as_slice()),
            (
                "current_touch_split_b10",
                current_touch_split_b10.as_slice(),
            ),
            (
                "current_two_stage_border_split",
                current_two_stage_border_split.as_slice(),
            ),
            (
                "current_support_touch_split",
                current_support_touch_split.as_slice(),
            ),
            ("current_delta_hybrid", current_delta_hybrid.as_slice()),
            (
                "current_delta_hybrid_elongated",
                current_delta_hybrid_elongated.as_slice(),
            ),
            (
                "current_edge_repair_source",
                current_edge_repair_source.as_slice(),
            ),
            ("current_edge_repaired", current_edge_repaired.as_slice()),
            (
                "current_dark_grad_refined",
                current_dark_grad_refined.as_slice(),
            ),
            ("current_mild_source", current_mild_source.as_slice()),
            ("current_dark_grad_mild", current_dark_grad_mild.as_slice()),
            ("current_mild_support", current_mild_support.as_slice()),
            (
                "current_final_touch_split",
                current_final_touch_split.as_slice(),
            ),
            (
                "current_low_dark_grad_fill",
                current_low_dark_grad_fill.as_slice(),
            ),
            ("current_edge_fill", current_edge_fill.as_slice()),
            ("current_strip_fill", current_strip_fill.as_slice()),
            ("current_final", current_final.as_slice()),
            ("current_core_small", current_core_small.as_slice()),
            ("current_core", current_core.as_slice()),
            ("tight_core", tight_core.as_slice()),
            ("anchor_core", current_core.as_slice()),
            ("anchor_pruned", anchor_pruned.as_slice()),
            ("anchor_anchorbox", anchor_anchorbox.as_slice()),
            ("anchor_seedgrow_r14", anchor_seedgrow_r14.as_slice()),
            ("current_aux", current_final.as_slice()),
            ("current_wolf20_grow", wolf20_grow.as_slice()),
            ("current_sau20_tail_rescue", sau20_tail_rescue.as_slice()),
        ] {
            let Some(want) = expected.get(&(case.label.clone(), stage.to_owned())) else {
                return Err(format!("missing oracle hash for {} {stage}", case.label).into());
            };
            let got = sha256_hex(bytes);
            checked += 1;
            if got != *want {
                mismatches += 1;
                println!(
                    "MISMATCH label={} stage={} got={} want={}",
                    case.label, stage, got, want
                );
            }
            if let Some(output_dir) = args.output_dir.as_deref() {
                let dir = output_dir.join(&case.label);
                fs::create_dir_all(&dir)?;
                write_pgm(
                    &dir.join(format!("{stage}.pgm")),
                    case.width,
                    case.height,
                    bytes,
                )?;
            }
        }
    }
    println!("checked={} mismatches={}", checked, mismatches);
    if mismatches != 0 {
        return Err(format!("{mismatches} evidence masks differ from oracle").into());
    }
    Ok(())
}

impl Args {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut manifest = None;
        let mut input_dir = None;
        let mut stage_hashes = None;
        let mut ids = None;
        let mut output_dir = None;
        let mut oracle_input_dir = None;
        let mut iter = std::env::args_os().skip(1);
        while let Some(arg) = iter.next() {
            match arg.to_string_lossy().as_ref() {
                "--manifest" => manifest = Some(PathBuf::from(required(&mut iter, "--manifest")?)),
                "--input-dir" => {
                    input_dir = Some(PathBuf::from(required(&mut iter, "--input-dir")?))
                }
                "--stage-hashes" => {
                    stage_hashes = Some(PathBuf::from(required(&mut iter, "--stage-hashes")?));
                }
                "--ids" => {
                    let values = required_string(&mut iter, "--ids")?;
                    ids = Some(values.split(',').map(str::to_owned).collect());
                }
                "--output-dir" => {
                    output_dir = Some(PathBuf::from(required(&mut iter, "--output-dir")?))
                }
                "--oracle-input-dir" => {
                    oracle_input_dir =
                        Some(PathBuf::from(required(&mut iter, "--oracle-input-dir")?));
                }
                "-h" | "--help" => {
                    println!(
                        "usage: signedoff_mask_evidence_parity --manifest manifest.csv --input-dir stills --stage-hashes stage_hashes.csv [--ids j1,j2] [--output-dir out] [--oracle-input-dir dir]"
                    );
                    std::process::exit(0);
                }
                other => return Err(format!("unknown argument: {other}").into()),
            }
        }
        Ok(Self {
            manifest: manifest.ok_or("--manifest is required")?,
            input_dir: input_dir.ok_or("--input-dir is required")?,
            stage_hashes: stage_hashes.ok_or("--stage-hashes is required")?,
            ids,
            output_dir,
            oracle_input_dir,
        })
    }
}

fn required(
    iter: &mut impl Iterator<Item = std::ffi::OsString>,
    name: &str,
) -> Result<std::ffi::OsString, Box<dyn Error>> {
    iter.next()
        .ok_or_else(|| format!("{name} requires a value").into())
}

fn required_string(
    iter: &mut impl Iterator<Item = std::ffi::OsString>,
    name: &str,
) -> Result<String, Box<dyn Error>> {
    Ok(required(iter, name)?.to_string_lossy().into_owned())
}

fn load_cases(args: &Args) -> Result<Vec<Case>, Box<dyn Error>> {
    let mut reader = csv::Reader::from_path(&args.manifest)?;
    let headers = reader.headers()?.clone();
    let id_idx = index_of(&headers, "id")?;
    let resolution_idx = index_of(&headers, "resolution")?;
    let image_idx = index_of(&headers, "image")?;
    let mut cases = Vec::new();
    for row in reader.records() {
        let row = row?;
        let label = row.get(id_idx).ok_or("missing id")?.to_owned();
        if args.ids.as_ref().is_some_and(|ids| !ids.contains(&label)) {
            continue;
        }
        let (width, height) =
            parse_resolution(row.get(resolution_idx).ok_or("missing resolution")?)?;
        let image_rel = row.get(image_idx).ok_or("missing image")?;
        cases.push(Case {
            label,
            width,
            height,
            gray_path: args.input_dir.join(image_rel),
        });
    }
    Ok(cases)
}

fn load_stage_hashes(path: &Path) -> Result<BTreeMap<(String, String), String>, Box<dyn Error>> {
    let mut reader = csv::Reader::from_path(path)?;
    let headers = reader.headers()?.clone();
    let config_idx = index_of(&headers, "config")?;
    let label_idx = index_of(&headers, "label")?;
    let stage_idx = index_of(&headers, "stage")?;
    let sha_idx = index_of(&headers, "sha256")?;
    let mut out = BTreeMap::new();
    for row in reader.records() {
        let row = row?;
        if row.get(config_idx) != Some("best_isolated_mined") {
            continue;
        }
        let stage = row.get(stage_idx).ok_or("missing stage")?;
        if !stage.starts_with("evidence_")
            && stage != "support_dark_grad_abs"
            && stage != "marker_core"
            && stage != "current_sau20_box"
            && stage != "current_sau6_box"
            && stage != "current_cell_b16_d12"
            && stage != "current_raw_evidence"
            && stage != "current_support_g8"
            && stage != "current_wolf_box_seed_guarded"
            && stage != "current_wolf_box_shadowclip"
            && stage != "current_source"
            && stage != "current_noisemid"
            && stage != "current_gated"
            && stage != "current_cleaned"
            && stage != "current_sparse"
            && stage != "current_strip"
            && stage != "current_strip_edge"
            && stage != "current_large_split"
            && stage != "current_small_nonedge"
            && stage != "current_m8_split"
            && stage != "current_m8_clean"
            && stage != "current_anchored"
            && stage != "current_touch_split_b10"
            && stage != "current_two_stage_border_split"
            && stage != "current_support_touch_split"
            && stage != "current_delta_hybrid"
            && stage != "current_delta_hybrid_elongated"
            && stage != "current_edge_repair_source"
            && stage != "current_edge_repaired"
            && stage != "current_dark_grad_refined"
            && stage != "current_mild_source"
            && stage != "current_dark_grad_mild"
            && stage != "current_mild_support"
            && stage != "current_final_touch_split"
            && stage != "current_low_dark_grad_fill"
            && stage != "current_edge_fill"
            && stage != "current_strip_fill"
            && stage != "current_final"
            && stage != "current_core_small"
            && stage != "current_core"
            && stage != "tight_core"
            && stage != "anchor_core"
            && stage != "anchor_pruned"
            && stage != "anchor_anchorbox"
            && stage != "anchor_seedgrow_r14"
            && stage != "current_aux"
            && stage != "current_wolf20_grow"
            && stage != "current_sau20_tail_rescue"
        {
            continue;
        }
        out.insert(
            (
                row.get(label_idx).ok_or("missing label")?.to_owned(),
                stage.to_owned(),
            ),
            row.get(sha_idx).ok_or("missing sha256")?.to_owned(),
        );
    }
    Ok(out)
}

fn index_of(headers: &csv::StringRecord, name: &str) -> Result<usize, Box<dyn Error>> {
    headers
        .iter()
        .position(|header| header == name)
        .ok_or_else(|| format!("missing column {name}").into())
}

fn parse_resolution(value: &str) -> Result<(usize, usize), Box<dyn Error>> {
    let (width, height) = value
        .split_once('x')
        .ok_or_else(|| format!("invalid resolution: {value}"))?;
    Ok((width.parse()?, height.parse()?))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn write_pgm(path: &Path, width: usize, height: usize, bytes: &[u8]) -> Result<(), Box<dyn Error>> {
    let mut out = format!("P5\n{} {}\n255\n", width, height).into_bytes();
    out.extend_from_slice(&bytes[..width.saturating_mul(height)]);
    fs::write(path, out)?;
    Ok(())
}

fn read_image_luma(path: &Path, width: usize, height: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let image = image::ImageReader::open(path)?.decode()?.to_luma8();
    if image.width() as usize != width || image.height() as usize != height {
        return Err(format!(
            "image {} metadata {}x{} does not match expected {}x{}",
            path.display(),
            image.width(),
            image.height(),
            width,
            height
        )
        .into());
    }
    Ok(image.into_raw())
}

#[allow(dead_code)]
fn read_pgm_luma(path: &Path, width: usize, height: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let bytes = fs::read(path)?;
    let mut pos = 0usize;
    let magic = next_pgm_token(&bytes, &mut pos).ok_or("missing PGM magic")?;
    if magic != b"P5" {
        return Err(format!("unsupported PGM magic in {}", path.display()).into());
    }
    let pgm_width: usize =
        std::str::from_utf8(next_pgm_token(&bytes, &mut pos).ok_or("missing PGM width")?)?
            .parse()?;
    let pgm_height: usize =
        std::str::from_utf8(next_pgm_token(&bytes, &mut pos).ok_or("missing PGM height")?)?
            .parse()?;
    let max_value: usize =
        std::str::from_utf8(next_pgm_token(&bytes, &mut pos).ok_or("missing PGM max value")?)?
            .parse()?;
    if pgm_width != width || pgm_height != height || max_value != 255 {
        return Err(format!(
            "PGM {} metadata {}x{} max {} does not match expected {}x{} max 255",
            path.display(),
            pgm_width,
            pgm_height,
            max_value,
            width,
            height
        )
        .into());
    }
    while bytes.get(pos).is_some_and(u8::is_ascii_whitespace) {
        pos += 1;
    }
    let pixels = width.saturating_mul(height);
    if bytes.len().saturating_sub(pos) < pixels {
        return Err(format!("PGM {} has too few pixel bytes", path.display()).into());
    }
    Ok(bytes[pos..pos + pixels].to_vec())
}

fn next_pgm_token<'a>(bytes: &'a [u8], pos: &mut usize) -> Option<&'a [u8]> {
    loop {
        while bytes.get(*pos).is_some_and(u8::is_ascii_whitespace) {
            *pos += 1;
        }
        if bytes.get(*pos) == Some(&b'#') {
            while bytes.get(*pos).is_some_and(|b| *b != b'\n') {
                *pos += 1;
            }
            continue;
        }
        break;
    }
    let start = *pos;
    while bytes.get(*pos).is_some_and(|b| !b.is_ascii_whitespace()) {
        *pos += 1;
    }
    (*pos > start).then_some(&bytes[start..*pos])
}
