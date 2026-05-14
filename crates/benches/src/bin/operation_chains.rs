use eidos_benches::{
    BenchFrameSize, BenchInputFixture, FixtureFormat, deterministic_frame_fixture,
    with_input_fixture,
};
use eidos_contour::{ContourFinder, ContourFinderArgs, ContourFinderConfig, ContourTraceAlgorithm};
use eidos_core::{
    ColorSpace, EidosError, FourCc, FrameLease, LumaFrame, MaskFrame, MediaFormat, Resolution,
    Rgba8,
};
use eidos_draw::{ContourDrawArgs, ContourDrawer, DrawConfig};
use eidos_mask::{AdaptiveMeanThreshold, AdaptiveThresholdConfig, ThresholdArgs};
use std::time::Instant;

const DEFAULT_RADIUS: usize = 12;
const DEFAULT_OFFSET: i16 = 4;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let chain = arg_value(&args, "--chain").unwrap_or_else(|| "mask-contour-draw".to_string());
    let iterations = arg_value(&args, "--iterations")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(10)
        .max(1);
    let width = arg_value(&args, "--width")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(1920);
    let height = arg_value(&args, "--height")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(1080);
    let fixture = arg_value(&args, "--fixture")
        .as_deref()
        .map(parse_fixture)
        .transpose()?
        .unwrap_or(BenchInputFixture::CameraFrame);
    let markdown_out = arg_value(&args, "--out");

    let size = BenchFrameSize { width, height };
    let report = match normalize_arg(&chain).as_str() {
        "maskcontourdraw" => run_mask_contour_draw_chain(size, iterations, fixture)?,
        _ => return Err(format!("invalid --chain `{chain}`").into()),
    };
    let markdown = report.to_markdown();
    if let Some(path) = markdown_out {
        std::fs::write(path, markdown)?;
    } else {
        print!("{markdown}");
    }
    Ok(())
}

fn run_mask_contour_draw_chain(
    size: BenchFrameSize,
    iterations: u64,
    fixture: BenchInputFixture,
) -> Result<ChainReport, EidosError> {
    let setup_start = Instant::now();
    let src = with_input_fixture(fixture, || {
        deterministic_frame_fixture(size, FixtureFormat::Grey, 0).build()
    })?;
    let src = LumaFrame::try_from_frame(src)?;
    let mut mask = allocate_mask(size)?;
    let mut overlay = allocate_rgb(size)?;
    let mut threshold = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: DEFAULT_RADIUS,
        offset: DEFAULT_OFFSET,
    });
    let mut contour = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    });
    let mut drawer = ContourDrawer::new(
        Rgba8 {
            r: 255,
            g: 0,
            b: 0,
            a: 255,
        },
        DrawConfig::default(),
    );
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();

    let start = Instant::now();
    let mut stage = ChainStageTimes::default();
    let mut checksum = 0u64;
    let mut last_contours = 0usize;
    let mut last_points = 0usize;
    for _ in 0..iterations {
        let stage_start = Instant::now();
        threshold.apply(ThresholdArgs {
            src: src.as_frame(),
            dst: &mut mask,
        })?;
        stage.threshold_ns += stage_start.elapsed().as_nanos();

        let stage_start = Instant::now();
        let contours = contour.apply(ContourFinderArgs { mask: &mask })?;
        stage.contour_ns += stage_start.elapsed().as_nanos();
        last_contours = contours.items.len();
        last_points = contours
            .items
            .iter()
            .map(|contour| contour.points.len())
            .sum::<usize>();

        let stage_start = Instant::now();
        copy_mask_to_rgb(mask.as_frame(), &mut overlay)?;
        stage.mask_to_rgb_ns += stage_start.elapsed().as_nanos();

        let stage_start = Instant::now();
        drawer.apply(ContourDrawArgs {
            frame: &mut overlay,
            contours: &contours,
        })?;
        stage.draw_ns += stage_start.elapsed().as_nanos();
        checksum = checksum
            .wrapping_add(last_contours as u64)
            .wrapping_add(last_points as u64);
    }

    Ok(ChainReport {
        name: "mask_contour_draw",
        fixture,
        size,
        iterations,
        setup_elapsed_ns,
        operation_elapsed_ns: start.elapsed().as_nanos(),
        stage,
        checksum,
        last_contours,
        last_points,
    })
}

fn allocate_mask(size: BenchFrameSize) -> Result<MaskFrame, EidosError> {
    let format = MediaFormat::new(FourCc::R8, resolution(size)?, ColorSpace::Unknown);
    MaskFrame::try_from_frame(FrameLease::allocate_host_owned(format, 0)?)
}

fn allocate_rgb(size: BenchFrameSize) -> Result<FrameLease, EidosError> {
    let format = MediaFormat::new(FourCc::RGB3, resolution(size)?, ColorSpace::Srgb);
    Ok(FrameLease::allocate_host_owned(format, 0)?)
}

fn resolution(size: BenchFrameSize) -> Result<Resolution, EidosError> {
    Resolution::new(size.width, size.height).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "chain dimensions must be non-zero",
    })
}

fn copy_mask_to_rgb(mask: &FrameLease, rgb: &mut FrameLease) -> Result<(), EidosError> {
    let shape = mask.plane_shape(0)?;
    let mask_rows = mask.visible_rows(0)?;
    let mut rgb_rows = rgb.visible_rows_mut(0)?;
    rgb_rows.for_each_row_mut(|y, mut dst_row| {
        let Some(mask_row) = mask_rows.row(y) else {
            return;
        };
        for (pixel, value) in dst_row
            .data()
            .chunks_exact_mut(3)
            .take(shape.width)
            .zip(mask_row.data().iter().copied())
        {
            pixel.fill(value);
        }
    });
    Ok(())
}

struct ChainReport {
    name: &'static str,
    fixture: BenchInputFixture,
    size: BenchFrameSize,
    iterations: u64,
    setup_elapsed_ns: u128,
    operation_elapsed_ns: u128,
    stage: ChainStageTimes,
    checksum: u64,
    last_contours: usize,
    last_points: usize,
}

#[derive(Default)]
struct ChainStageTimes {
    threshold_ns: u128,
    contour_ns: u128,
    mask_to_rgb_ns: u128,
    draw_ns: u128,
}

impl ChainReport {
    fn ns_per_iter(&self) -> u128 {
        self.operation_elapsed_ns / u128::from(self.iterations)
    }

    fn to_markdown(&self) -> String {
        format!(
            "# Eidos Operation Chain Metrics\n\n| Chain | Fixture | Size | Iterations | Time/iter | Total op time | Setup | Threshold/iter | Contour/iter | Mask->RGB/iter | Draw/iter | Last Contours | Last Points | Checksum |\n| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n| {} | {} | {}x{} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            self.name,
            self.fixture.label(),
            self.size.width,
            self.size.height,
            self.iterations,
            format_time(self.ns_per_iter()),
            format_time(self.operation_elapsed_ns),
            format_time(self.setup_elapsed_ns),
            format_time(self.stage.threshold_ns / u128::from(self.iterations)),
            format_time(self.stage.contour_ns / u128::from(self.iterations)),
            format_time(self.stage.mask_to_rgb_ns / u128::from(self.iterations)),
            format_time(self.stage.draw_ns / u128::from(self.iterations)),
            self.last_contours,
            self.last_points,
            self.checksum,
        )
    }
}

fn parse_fixture(value: &str) -> Result<BenchInputFixture, Box<dyn std::error::Error>> {
    BenchInputFixture::parse(value).ok_or_else(|| format!("invalid fixture `{value}`").into())
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|window| window[0] == name)
        .map(|window| window[1].clone())
}

fn normalize_arg(value: &str) -> String {
    value
        .chars()
        .filter(|ch| *ch != '_' && *ch != '-' && !ch.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

fn format_time(ns: u128) -> String {
    if ns >= 1_000_000 {
        format!("{:.2} ms", ns as f64 / 1_000_000.0)
    } else if ns >= 1_000 {
        format!("{:.2} us", ns as f64 / 1_000.0)
    } else {
        format!("{ns} ns")
    }
}
