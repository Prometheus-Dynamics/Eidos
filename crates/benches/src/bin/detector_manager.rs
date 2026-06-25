use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

#[path = "detector_manager/manager.rs"]
mod manager;
#[path = "detector_manager/reports.rs"]
mod reports;

use manager::DetectorManager;
use reports::{meta_value, print_usage, required_meta_value, validate_dictionary};
const DETECTOR_ID: &str = "reference-oracle-still-hybrid-20260531";
const MODE: &str = "REFERENCE_ORACLE_CONDITIONAL_NOT_DEPLOYABLE";
const DEFAULT_HOST: &str = "root@172.31.250.1";
const DEFAULT_BASE: &str = "/var/lib/helios/eidos-opencv-neon/eidos";
const HYBRID_NAME: &str = "video_aruco_component_prefilter_still_hybrid_20260531";
const FAST_NAME: &str = "video_aruco_component_prefilter_lattice_homography_guarded_20260531";
const SLOW_NAME: &str = "video_aruco_component_prefilter";
const PRODUCTION_NAME: &str = "video_aruco_component_prefilter_current_musl_pgo_use_20260531";
const CANDIDATE_ID: &str = "deployable-universal-profile-v2";
const CANDIDATE_MODE: &str = "SINGLE_ARTIFACT_UNIFORM_ARGS";
const FAST_CANDIDATE_ID: &str = CANDIDATE_ID;

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse(env::args().skip(1).collect())?;
    let manager = DetectorManager::new(cli.host, cli.base, cli.out);
    match cli.command {
        CommandKind::Provenance => {
            let provenance = manager.provenance()?;
            print!("{}", provenance.render());
        }
        CommandKind::Manifest => {
            let report = manager.run_manifest(DetectorSpec::ReferenceOracle)?;
            print!("{}", report.render());
        }
        CommandKind::CandidateProvenance => {
            let provenance = manager.candidate_provenance()?;
            print!("{}", provenance.render());
        }
        CommandKind::CandidateManifest => {
            let report = manager.run_manifest(DetectorSpec::DeployableCandidateV0)?;
            print!("{}", report.render());
        }
        CommandKind::FastCandidateManifest => {
            let report = manager.run_manifest(DetectorSpec::DeployableFastCandidateV1)?;
            print!("{}", report.render());
        }
        CommandKind::Meta { path } => {
            let request = RawRequest::from_meta(&path)?;
            let report =
                manager.run_local_raw(DetectorSpec::DeployableFastCandidateV1, &request)?;
            print!("{}", report.render());
        }
        CommandKind::OracleMeta { path } => {
            let request = RawRequest::from_meta(&path)?;
            let report = manager.run_local_raw(DetectorSpec::ReferenceOracle, &request)?;
            print!("{}", report.render());
        }
        CommandKind::Raw(request) => {
            let report =
                manager.run_local_raw(DetectorSpec::DeployableFastCandidateV1, &request)?;
            print!("{}", report.render());
        }
        CommandKind::OracleRaw(request) => {
            let report = manager.run_local_raw(DetectorSpec::ReferenceOracle, &request)?;
            print!("{}", report.render());
        }
    }
    Ok(())
}

#[derive(Debug)]
struct Cli {
    command: CommandKind,
    host: String,
    base: String,
    out: Option<String>,
}

#[derive(Debug)]
enum CommandKind {
    Provenance,
    Manifest,
    CandidateProvenance,
    CandidateManifest,
    FastCandidateManifest,
    Meta { path: PathBuf },
    OracleMeta { path: PathBuf },
    Raw(RawRequest),
    OracleRaw(RawRequest),
}

#[derive(Clone, Copy, Debug)]
enum DetectorSpec {
    ReferenceOracle,
    DeployableCandidateV0,
    DeployableFastCandidateV1,
}

impl Cli {
    fn parse(args: Vec<String>) -> Result<Self, Box<dyn Error>> {
        if args.is_empty() || args.iter().any(|arg| arg == "-h" || arg == "--help") {
            print_usage();
            std::process::exit(0);
        }

        let mut host = env::var("CM5_HOST").unwrap_or_else(|_| DEFAULT_HOST.to_string());
        let mut base = env::var("CM5_BASE").unwrap_or_else(|_| DEFAULT_BASE.to_string());
        let mut out = None;
        let mut width = None;
        let mut height = None;
        let mut dictionary = "apriltag16h5".to_string();

        let command_name = args[0].clone();
        let mut positionals = Vec::new();
        let mut i = 1usize;
        while i < args.len() {
            match args[i].as_str() {
                "--host" => {
                    i += 1;
                    host = args.get(i).ok_or("--host requires a value")?.clone();
                }
                "--base" => {
                    i += 1;
                    base = args.get(i).ok_or("--base requires a value")?.clone();
                }
                "--out" => {
                    i += 1;
                    out = Some(args.get(i).ok_or("--out requires a value")?.clone());
                }
                "--width" => {
                    i += 1;
                    width = Some(args.get(i).ok_or("--width requires a value")?.parse()?);
                }
                "--height" => {
                    i += 1;
                    height = Some(args.get(i).ok_or("--height requires a value")?.parse()?);
                }
                "--dictionary" => {
                    i += 1;
                    dictionary = args.get(i).ok_or("--dictionary requires a value")?.clone();
                    validate_dictionary(&dictionary)?;
                }
                other if other.starts_with("--") => {
                    return Err(format!("unknown option `{other}`").into());
                }
                positional => positionals.push(positional.to_string()),
            }
            i += 1;
        }

        let command = match command_name.as_str() {
            "provenance" => CommandKind::Provenance,
            "manifest" => CommandKind::Manifest,
            "candidate-provenance" => CommandKind::CandidateProvenance,
            "candidate-manifest" => CommandKind::CandidateManifest,
            "fast-candidate-manifest" => CommandKind::FastCandidateManifest,
            "meta" => {
                let path = positionals.first().ok_or("meta requires a metadata path")?;
                CommandKind::Meta {
                    path: PathBuf::from(path),
                }
            }
            "oracle-meta" => {
                let path = positionals
                    .first()
                    .ok_or("oracle-meta requires a metadata path")?;
                CommandKind::OracleMeta {
                    path: PathBuf::from(path),
                }
            }
            "raw" => {
                let path = positionals.first().ok_or("raw requires a raw file path")?;
                let width = width.ok_or("raw requires --width")?;
                let height = height.ok_or("raw requires --height")?;
                validate_dictionary(&dictionary)?;
                CommandKind::Raw(RawRequest {
                    raw: PathBuf::from(path),
                    width,
                    height,
                    dictionary,
                })
            }
            "oracle-raw" => {
                let path = positionals
                    .first()
                    .ok_or("oracle-raw requires a raw file path")?;
                let width = width.ok_or("oracle-raw requires --width")?;
                let height = height.ok_or("oracle-raw requires --height")?;
                validate_dictionary(&dictionary)?;
                CommandKind::OracleRaw(RawRequest {
                    raw: PathBuf::from(path),
                    width,
                    height,
                    dictionary,
                })
            }
            other => return Err(format!("unknown command `{other}`").into()),
        };

        Ok(Self {
            command,
            host,
            base,
            out,
        })
    }
}

#[derive(Debug)]
struct RawRequest {
    raw: PathBuf,
    width: u32,
    height: u32,
    dictionary: String,
}

impl RawRequest {
    fn from_meta(path: &Path) -> Result<Self, Box<dyn Error>> {
        let text = fs::read_to_string(path)?;
        let raw = required_meta_value(&text, "raw")?;
        let width = required_meta_value(&text, "width")?.parse()?;
        let height = required_meta_value(&text, "height")?.parse()?;
        let dictionary = meta_value(&text, "dictionary").unwrap_or_else(|| "apriltag16h5".into());
        validate_dictionary(&dictionary)?;
        Ok(Self {
            raw: PathBuf::from(raw),
            width,
            height,
            dictionary,
        })
    }
}
