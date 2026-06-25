use super::*;

#[derive(Clone, Debug)]
pub(super) struct Args {
    pub(super) max_frames: Option<usize>,
    pub(super) width: Option<u32>,
    pub(super) height: Option<u32>,
    pub(super) backend: BackendChoice,
    pub(super) dictionary: ArucoDictionaryKind,
    pub(super) capture_dir: PathBuf,
    pub(super) profile: DetectorProfile,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            max_frames: None,
            width: Some(1280),
            height: Some(720),
            backend: BackendChoice::Auto,
            dictionary: ArucoDictionaryKind::AprilTag16h5,
            capture_dir: default_capture_dir(),
            profile: DetectorProfile::CurrentNoRescue,
        }
    }
}

impl Args {
    pub(super) fn parse() -> Result<Self, Box<dyn Error>> {
        let mut args = Self::default();
        let mut iter = std::env::args().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--frames" => {
                    let value = iter.next().ok_or("--frames requires a value")?;
                    args.max_frames = Some(value.parse()?);
                }
                "--width" => {
                    let value = iter.next().ok_or("--width requires a value")?;
                    args.width = Some(value.parse()?);
                }
                "--height" => {
                    let value = iter.next().ok_or("--height requires a value")?;
                    args.height = Some(value.parse()?);
                }
                "--backend" => {
                    let value = iter.next().ok_or("--backend requires a value")?;
                    args.backend = parse_backend_choice(&value)?;
                }
                "--dictionary" => {
                    let value = iter.next().ok_or("--dictionary requires a value")?;
                    args.dictionary = parse_dictionary(&value)?;
                }
                "--capture-dir" => {
                    let value = iter.next().ok_or("--capture-dir requires a value")?;
                    args.capture_dir = PathBuf::from(value);
                }
                "--profile" => {
                    let value = iter.next().ok_or("--profile requires a value")?;
                    args.profile = parse_detector_profile(&value)?;
                }
                "--help" | "-h" => {
                    println!(
                        "usage: styx_aruco16h5_realtime [--frames N] [--width W --height H] [--backend libcamera|v4l2|auto] [--dictionary apriltag16h5|apriltag36h11] [--profile current-no-rescue|tested-still-fast|universal-3000] [--capture-dir DIR]\n\
                         default: --backend auto --width 1280 --height 720 --profile current-no-rescue"
                    );
                    std::process::exit(0);
                }
                other => return Err(format!("unknown argument `{other}`").into()),
            }
        }
        if args.width.is_some() != args.height.is_some() {
            return Err("--width and --height must be supplied together".into());
        }
        Ok(args)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DetectorProfile {
    CurrentNoRescue,
    TestedStillFast,
    Universal3000,
}

impl DetectorProfile {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::CurrentNoRescue => "current-no-rescue",
            Self::TestedStillFast => "tested-still-fast",
            Self::Universal3000 => "universal-3000",
        }
    }

    pub(super) fn raw_runner_profile(self) -> &'static str {
        match self {
            Self::CurrentNoRescue => "current-no-rescue",
            Self::TestedStillFast => "cm5-universal-3000",
            Self::Universal3000 => "cm5-universal-3000",
        }
    }

    pub(super) fn detector_label(self) -> &'static str {
        match self {
            Self::CurrentNoRescue => "LiveFastedgeDetector::new_current_reviewed",
            Self::TestedStillFast | Self::Universal3000 => {
                "RealtimeComponentPrefilterDetector::detect_luma"
            }
        }
    }
}

fn parse_detector_profile(value: &str) -> Result<DetectorProfile, Box<dyn Error>> {
    match value.to_ascii_lowercase().replace(['_', '-'], "").as_str() {
        "currentnorescue" | "currentfast" | "norescuefast" => Ok(DetectorProfile::CurrentNoRescue),
        "testedstillfast" | "stillfast" => Ok(DetectorProfile::TestedStillFast),
        "universal3000" | "universal" | "cm5universal3000" => Ok(DetectorProfile::Universal3000),
        other => Err(format!("unsupported detector profile `{other}`").into()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BackendChoice {
    Libcamera,
    V4l2,
    Auto,
}

impl BackendChoice {
    pub(super) fn priority(self) -> Vec<BackendKind> {
        match self {
            Self::Libcamera => vec![BackendKind::Libcamera],
            Self::V4l2 => vec![BackendKind::V4l2],
            Self::Auto => vec![BackendKind::Libcamera, BackendKind::V4l2],
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Libcamera => "libcamera",
            Self::V4l2 => "v4l2",
            Self::Auto => "auto",
        }
    }
}

fn default_capture_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| {
            home.join("Pictures")
                .join("Webcam")
                .join("eidos-live-captures")
        })
        .unwrap_or_else(|| PathBuf::from("eidos-live-captures"))
}

fn parse_dictionary(value: &str) -> Result<ArucoDictionaryKind, Box<dyn Error>> {
    match value.to_ascii_lowercase().replace(['_', '-'], "").as_str() {
        "apriltag16h5" | "tag16h5" | "16h5" => Ok(ArucoDictionaryKind::AprilTag16h5),
        "apriltag36h11" | "tag36h11" | "36h11" => Ok(ArucoDictionaryKind::AprilTag36h11),
        other => Err(format!("unsupported live dictionary `{other}`").into()),
    }
}

fn parse_backend_choice(value: &str) -> Result<BackendChoice, Box<dyn Error>> {
    match value.to_ascii_lowercase().replace(['_', '-'], "").as_str() {
        "libcamera" | "libcam" => Ok(BackendChoice::Libcamera),
        "v4l2" | "video4linux" | "video4linux2" => Ok(BackendChoice::V4l2),
        "auto" => Ok(BackendChoice::Auto),
        other => Err(format!("unsupported camera backend `{other}`").into()),
    }
}

pub(super) fn spawn_enter_capture_thread() -> mpsc::Receiver<()> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            if line.is_err() || tx.send(()).is_err() {
                break;
            }
        }
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detector_profiles_use_current_names_without_legacy_aliases() {
        assert_eq!(
            parse_detector_profile("current-no-rescue").unwrap(),
            DetectorProfile::CurrentNoRescue
        );
        assert_eq!(
            parse_detector_profile("tested-still-fast").unwrap(),
            DetectorProfile::TestedStillFast
        );
        assert_eq!(
            parse_detector_profile("universal-3000").unwrap(),
            DetectorProfile::Universal3000
        );
        assert_eq!(DetectorProfile::Universal3000.label(), "universal-3000");
    }
}
