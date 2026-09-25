use crate::FixtureFormat;
use eidos_core::{CvDimensions, CvOperationMetrics};
use eidos_scratch::ScratchDiagnostics;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BenchFrameSize {
    pub width: u32,
    pub height: u32,
}

impl BenchFrameSize {
    pub const VGA: Self = Self {
        width: 640,
        height: 480,
    };
    pub const HD: Self = Self {
        width: 1280,
        height: 720,
    };
    pub const FHD: Self = Self {
        width: 1920,
        height: 1080,
    };
    pub const COMMON_CAMERA_FORMATS: &'static [FixtureFormat] = &[
        FixtureFormat::Grey,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgb3,
        FixtureFormat::Yuyv,
    ];

    pub fn pixels(self) -> usize {
        self.width as usize * self.height as usize
    }

    pub fn label(self) -> &'static str {
        match (self.width, self.height) {
            (640, 480) => "640x480",
            (1280, 720) => "1280x720",
            (1920, 1080) => "1920x1080",
            _ => "custom",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchReusePolicy {
    ConstructPerIteration,
    ReuseOperation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BenchInputFixture {
    Gradient,
    Random,
    Sparse,
    Dense,
    EqualRows,
    Flat,
    CameraFrame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchCacheMode {
    Default,
    Warm,
    Cold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchPrimitiveFamily {
    Frame,
    Mask,
    Filter,
    Sampling,
    Geometry,
    Color,
    Contour,
    Calibration,
    Motion,
    Temporal,
    Draw,
    Aruco,
    Detectors,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchScenario {
    pub name: String,
    pub family: BenchPrimitiveFamily,
    pub crate_name: &'static str,
    pub operation: &'static str,
    pub format: &'static str,
    pub output_format: &'static str,
    pub size: BenchFrameSize,
    pub roi_size: Option<BenchFrameSize>,
    pub stride_policy: &'static str,
    pub reuse_policy: BenchReusePolicy,
    pub input_fixture: BenchInputFixture,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScratchReuseObservation {
    pub iterations: usize,
    pub reused: ScratchDiagnostics,
    pub one_shot_growth_events: u64,
    pub one_shot_peak_capacity_bytes: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchmarkHarness {
    CustomSmoke,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HardwareInfo {
    pub cpu_model: String,
    pub compiler_profile: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BenchMeasurement {
    pub iterations: u64,
    pub setup_elapsed_ns: u128,
    pub operation_elapsed_ns: u128,
    pub elapsed_ns: u128,
    pub scratch_high_water_bytes: usize,
    pub retained_buffer_bytes: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchReport {
    pub harness: BenchmarkHarness,
    pub scenario: BenchScenario,
    pub hardware: HardwareInfo,
    pub measurement: BenchMeasurement,
    pub metrics_enabled: bool,
    pub operation_metrics: Option<CvOperationMetrics>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Regression {
    pub scenario_name: String,
    pub baseline_ns_per_iter: u128,
    pub candidate_ns_per_iter: u128,
    pub percent: i64,
}

impl BenchScenario {
    pub fn new(
        crate_name: &'static str,
        operation: &'static str,
        format: &'static str,
        size: BenchFrameSize,
        stride_policy: &'static str,
        reuse_policy: BenchReusePolicy,
    ) -> Self {
        Self {
            name: format!(
                "{crate_name}/{operation}/{format}/{}/{stride_policy}/{}",
                size.label(),
                reuse_policy.label()
            ),
            family: BenchPrimitiveFamily::for_crate(crate_name),
            crate_name,
            operation,
            format,
            output_format: format,
            size,
            roi_size: None,
            stride_policy,
            reuse_policy,
            input_fixture: BenchInputFixture::Gradient,
        }
    }

    pub fn with_output_format(mut self, output_format: &'static str) -> Self {
        self.output_format = output_format;
        self
    }

    pub fn with_input_fixture(mut self, fixture: BenchInputFixture) -> Self {
        self.input_fixture = fixture;
        if fixture != BenchInputFixture::Gradient {
            self.name = format!("{}/fixture:{}", self.name, fixture.label());
        }
        self
    }

    pub fn with_roi_size(mut self, roi_size: BenchFrameSize) -> Self {
        self.roi_size = Some(roi_size);
        self
    }

    pub fn roi_label(&self) -> String {
        match self.roi_size {
            Some(size) => format!("{}x{}", size.width, size.height),
            None => "full-frame".to_string(),
        }
    }
}

impl BenchInputFixture {
    pub const BENCH_SUITE: &'static [Self] = &[
        Self::Gradient,
        Self::Random,
        Self::Sparse,
        Self::Dense,
        Self::EqualRows,
        Self::Flat,
        Self::CameraFrame,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Gradient => "gradient",
            Self::Random => "random",
            Self::Sparse => "sparse",
            Self::Dense => "dense",
            Self::EqualRows => "equal_rows",
            Self::Flat => "flat",
            Self::CameraFrame => "camera_frame",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "gradient" | "grad" => Some(Self::Gradient),
            "random" | "noise" | "deterministic_noise" => Some(Self::Random),
            "sparse" => Some(Self::Sparse),
            "dense" => Some(Self::Dense),
            "equal" | "equal_rows" | "same_rows" => Some(Self::EqualRows),
            "flat" | "solid" => Some(Self::Flat),
            "camera" | "camera_frame" | "real" | "real_frame" => Some(Self::CameraFrame),
            _ => None,
        }
    }
}

impl BenchCacheMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Warm => "warm",
            Self::Cold => "cold",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "default" | "normal" | "baseline" => Some(Self::Default),
            "warm" | "warm-cache" | "cache-warm" => Some(Self::Warm),
            "cold" | "cold-cache" | "cache-cold" => Some(Self::Cold),
            _ => None,
        }
    }
}

impl BenchMeasurement {
    pub fn ns_per_iter(self) -> u128 {
        if self.iterations == 0 {
            0
        } else if self.operation_elapsed_ns != 0 {
            self.operation_elapsed_ns / self.iterations as u128
        } else {
            self.elapsed_ns / self.iterations as u128
        }
    }

    pub fn from_operation(iterations: u64, operation_elapsed_ns: u128) -> Self {
        Self {
            iterations,
            setup_elapsed_ns: 0,
            operation_elapsed_ns,
            elapsed_ns: operation_elapsed_ns,
            scratch_high_water_bytes: 0,
            retained_buffer_bytes: 0,
        }
    }
}

impl BenchReport {
    pub fn selected_path_label(&self) -> String {
        self.operation_metrics
            .as_ref()
            .map(|metrics| format!("{:?}", metrics.selected_path))
            .unwrap_or_else(|| "n/a".to_string())
    }

    pub fn selected_backend_label(&self) -> String {
        self.operation_metrics
            .as_ref()
            .map(|metrics| format!("{:?}", metrics.selected_backend))
            .unwrap_or_else(|| "n/a".to_string())
    }

    pub fn selected_parallelism_label(&self) -> String {
        self.operation_metrics
            .as_ref()
            .map(|metrics| format!("{:?}", metrics.selected_parallelism))
            .unwrap_or_else(|| "n/a".to_string())
    }

    pub fn worker_threads(&self) -> String {
        self.operation_metrics
            .as_ref()
            .map(|metrics| metrics.worker_threads.to_string())
            .unwrap_or_else(|| "n/a".to_string())
    }

    pub fn metrics_input_format(&self) -> String {
        self.operation_metrics
            .as_ref()
            .and_then(|metrics| metrics.input_format)
            .map(format_fourcc)
            .unwrap_or_else(|| "n/a".to_string())
    }

    pub fn metrics_output_format(&self) -> String {
        self.operation_metrics
            .as_ref()
            .and_then(|metrics| metrics.output_format)
            .map(format_fourcc)
            .unwrap_or_else(|| "n/a".to_string())
    }

    pub fn metrics_roi_label(&self) -> String {
        self.operation_metrics
            .as_ref()
            .and_then(|metrics| metrics.roi_dimensions)
            .map(format_dimensions)
            .unwrap_or_else(|| "full-frame".to_string())
    }

    pub fn to_stable_text(&self) -> String {
        format!(
            "format=eidos-bench-report-v1\nharness={:?}\nscenario={}\ncrate={}\noperation={}\ninput_fixture={}\ninput_format={}\noutput_format={}\ndimensions={}x{}\nroi={}\ncpu_model={}\ncompiler_profile={}\niterations={}\nsetup_elapsed_ns={}\noperation_elapsed_ns={}\nelapsed_ns={}\nns_per_iter={}\nscratch_high_water_bytes={}\nretained_buffer_bytes={}\nmetrics_enabled={}\nmetrics_selected_path={}\nmetrics_selected_backend={}\nmetrics_selected_parallelism={}\nmetrics_worker_threads={}\nmetrics_input_format={}\nmetrics_output_format={}\nmetrics_roi={}\nnotes=descriptive baseline measurement only\n",
            self.harness,
            self.scenario.name,
            self.scenario.crate_name,
            self.scenario.operation,
            self.scenario.input_fixture.label(),
            self.scenario.format,
            self.scenario.output_format,
            self.scenario.size.width,
            self.scenario.size.height,
            self.scenario.roi_label(),
            self.hardware.cpu_model,
            self.hardware.compiler_profile,
            self.measurement.iterations,
            self.measurement.setup_elapsed_ns,
            self.measurement.operation_elapsed_ns,
            self.measurement.elapsed_ns,
            self.measurement.ns_per_iter(),
            self.measurement.scratch_high_water_bytes,
            self.measurement.retained_buffer_bytes,
            self.metrics_enabled,
            self.selected_path_label(),
            self.selected_backend_label(),
            self.selected_parallelism_label(),
            self.worker_threads(),
            self.metrics_input_format(),
            self.metrics_output_format(),
            self.metrics_roi_label(),
        )
    }
}

fn format_dimensions(dimensions: CvDimensions) -> String {
    format!("{}x{}", dimensions.width, dimensions.height)
}

fn format_fourcc(fourcc: eidos_core::FourCc) -> String {
    format!("0x{:08x}", fourcc.to_u32())
}

impl BenchReusePolicy {
    pub fn label(self) -> &'static str {
        match self {
            Self::ConstructPerIteration => "one-shot",
            Self::ReuseOperation => "reused",
        }
    }
}

impl BenchPrimitiveFamily {
    pub fn for_crate(crate_name: &str) -> Self {
        match crate_name {
            "frame" => Self::Frame,
            "mask" => Self::Mask,
            "filter" => Self::Filter,
            "sampling" => Self::Sampling,
            "geometry" => Self::Geometry,
            "color" => Self::Color,
            "contour" => Self::Contour,
            "calibration" => Self::Calibration,
            "motion" => Self::Motion,
            "temporal" => Self::Temporal,
            "draw" => Self::Draw,
            "aruco" => Self::Aruco,
            "detectors" => Self::Detectors,
            _ => Self::Frame,
        }
    }
}
