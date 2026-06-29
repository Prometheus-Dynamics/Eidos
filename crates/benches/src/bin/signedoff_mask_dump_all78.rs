#![allow(clippy::print_stdout)]

use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

use eidos_mask::{
    SignedOffDimEvidence, SignedOffDimMaskArgs, SignedOffDimMaskBuilder, SignedOffDimMaskScratch,
};

#[derive(Clone, Debug)]
struct Case {
    label: String,
    width: usize,
    height: usize,
    path: PathBuf,
}

#[derive(Clone, Debug)]
struct Args {
    manifest: PathBuf,
    input_dir: PathBuf,
    out_dir: PathBuf,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    let cases = load_cases(&args)?;
    fs::create_dir_all(args.out_dir.join("input"))?;
    fs::create_dir_all(args.out_dir.join("current_final"))?;
    fs::create_dir_all(args.out_dir.join("current_core"))?;
    fs::create_dir_all(args.out_dir.join("tight_core"))?;
    fs::create_dir_all(args.out_dir.join("anchor_pruned"))?;
    fs::create_dir_all(args.out_dir.join("anchor_seedgrow_r14"))?;

    let mut scratch = SignedOffDimMaskScratch::default();
    let mut evidence = SignedOffDimEvidence::default();
    let mut current_final = Vec::new();
    let mut current_core_small = Vec::new();
    let mut current_core = Vec::new();
    let mut tight_core_small = Vec::new();
    let mut tight_core = Vec::new();
    let mut anchor_tightened = Vec::new();
    let mut anchor_repaired = Vec::new();
    let mut anchor_pruned = Vec::new();
    let mut anchor_seedgrow_r14 = Vec::new();

    for case in cases {
        let raw = read_image_luma(&case.path, case.width, case.height)?;
        write_gray_png(
            &args
                .out_dir
                .join("input")
                .join(format!("{}.png", case.label)),
            case.width,
            case.height,
            &raw,
        )?;
        let mask_args = SignedOffDimMaskArgs {
            luma: &raw,
            width: case.width,
            height: case.height,
        };

        let case_start = Instant::now();
        let mut last = Instant::now();
        SignedOffDimMaskBuilder::build_evidence(mask_args, &mut scratch, &mut evidence)?;
        let evidence_ms = last.elapsed().as_secs_f64() * 1000.0;
        last = Instant::now();
        SignedOffDimMaskBuilder::build_current_final_pipeline_with_options(
            mask_args,
            &mut scratch,
            &evidence,
            0.36,
            0.20,
            &mut current_final,
        )?;
        let current_final_ms = last.elapsed().as_secs_f64() * 1000.0;
        last = Instant::now();
        SignedOffDimMaskBuilder::build_core_from_current_final(
            mask_args,
            &mut scratch,
            &evidence,
            &current_final,
            &mut current_core_small,
            &mut current_core,
        )?;
        let current_core_ms = last.elapsed().as_secs_f64() * 1000.0;
        last = Instant::now();
        SignedOffDimMaskBuilder::build_current_core_with_options(
            mask_args,
            &mut scratch,
            &evidence,
            0.30,
            0.18,
            &mut tight_core_small,
            &mut tight_core,
        )?;
        let tight_core_ms = last.elapsed().as_secs_f64() * 1000.0;
        last = Instant::now();
        SignedOffDimMaskBuilder::selective_tight_component_replacement(
            mask_args,
            &mut scratch,
            &current_core,
            &tight_core,
            &mut anchor_tightened,
        )?;
        let tight_replace_ms = last.elapsed().as_secs_f64() * 1000.0;
        last = Instant::now();
        SignedOffDimMaskBuilder::elongated_repair_soft_body(
            mask_args,
            &mut scratch,
            &evidence,
            &anchor_tightened,
            &mut anchor_repaired,
        )?;
        let elongated_ms = last.elapsed().as_secs_f64() * 1000.0;
        last = Instant::now();
        SignedOffDimMaskBuilder::prune_low_marker_support_components(
            mask_args,
            &mut scratch,
            &evidence,
            &anchor_repaired,
            &mut anchor_pruned,
        )?;
        let prune_ms = last.elapsed().as_secs_f64() * 1000.0;
        last = Instant::now();
        SignedOffDimMaskBuilder::anchorbox_seed_grow_replace_r14(
            mask_args,
            &mut scratch,
            &evidence,
            &anchor_pruned,
            &mut anchor_seedgrow_r14,
        )?;
        let seedgrow_ms = last.elapsed().as_secs_f64() * 1000.0;
        let total_ms = case_start.elapsed().as_secs_f64() * 1000.0;

        write_gray_png(
            &args
                .out_dir
                .join("current_final")
                .join(format!("{}.png", case.label)),
            case.width,
            case.height,
            &current_final,
        )?;
        write_gray_png(
            &args
                .out_dir
                .join("current_core")
                .join(format!("{}.png", case.label)),
            case.width,
            case.height,
            &current_core,
        )?;
        write_gray_png(
            &args
                .out_dir
                .join("tight_core")
                .join(format!("{}.png", case.label)),
            case.width,
            case.height,
            &tight_core,
        )?;
        write_gray_png(
            &args
                .out_dir
                .join("anchor_pruned")
                .join(format!("{}.png", case.label)),
            case.width,
            case.height,
            &anchor_pruned,
        )?;
        write_gray_png(
            &args
                .out_dir
                .join("anchor_seedgrow_r14")
                .join(format!("{}.png", case.label)),
            case.width,
            case.height,
            &anchor_seedgrow_r14,
        )?;
        println!(
            "{},total_ms={:.3},evidence_ms={:.3},current_final_ms={:.3},current_core_ms={:.3},tight_core_ms={:.3},tight_replace_ms={:.3},elongated_ms={:.3},prune_ms={:.3},seedgrow_ms={:.3}",
            case.label,
            total_ms,
            evidence_ms,
            current_final_ms,
            current_core_ms,
            tight_core_ms,
            tight_replace_ms,
            elongated_ms,
            prune_ms,
            seedgrow_ms
        );
    }
    println!("{}", args.out_dir.display());
    Ok(())
}

impl Args {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut manifest = None;
        let mut input_dir = None;
        let mut out_dir = None;
        let mut iter = std::env::args_os().skip(1);
        while let Some(arg) = iter.next() {
            match arg.to_string_lossy().as_ref() {
                "--manifest" => manifest = Some(PathBuf::from(required(&mut iter, "--manifest")?)),
                "--input-dir" => {
                    input_dir = Some(PathBuf::from(required(&mut iter, "--input-dir")?))
                }
                "--out-dir" => out_dir = Some(PathBuf::from(required(&mut iter, "--out-dir")?)),
                "-h" | "--help" => {
                    println!(
                        "usage: signedoff_mask_dump_all78 --manifest manifest.csv --input-dir stills --out-dir out"
                    );
                    std::process::exit(0);
                }
                other => return Err(format!("unknown argument: {other}").into()),
            }
        }
        Ok(Self {
            manifest: manifest.ok_or("--manifest is required")?,
            input_dir: input_dir.ok_or("--input-dir is required")?,
            out_dir: out_dir.ok_or("--out-dir is required")?,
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
        let (width, height) =
            parse_resolution(row.get(resolution_idx).ok_or("missing resolution")?)?;
        let image_rel = row.get(image_idx).ok_or("missing image")?;
        cases.push(Case {
            label,
            width,
            height,
            path: args.input_dir.join(image_rel),
        });
    }
    Ok(cases)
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

fn write_gray_png(
    path: &Path,
    width: usize,
    height: usize,
    bytes: &[u8],
) -> Result<(), Box<dyn Error>> {
    let image = image::GrayImage::from_raw(
        width as u32,
        height as u32,
        bytes[..width * height].to_vec(),
    )
    .ok_or("failed to build PNG image")?;
    image.save(path)?;
    Ok(())
}
