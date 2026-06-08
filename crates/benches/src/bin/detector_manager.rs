use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    error::Error,
    ffi::OsStr,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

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

struct DetectorManager {
    host: String,
    base: String,
    out: String,
}

impl DetectorManager {
    fn new(host: String, base: String, out: Option<String>) -> Self {
        let out = out.unwrap_or_else(|| {
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_secs())
                .unwrap_or(0);
            format!("{base}/metrics/detector_manager_{timestamp}")
        });
        Self { host, base, out }
    }

    fn provenance(&self) -> Result<Provenance, Box<dyn Error>> {
        let hybrid = self.remote_bin(HYBRID_NAME);
        let fast = self.remote_bin(FAST_NAME);
        let slow = self.remote_bin(SLOW_NAME);
        Ok(Provenance {
            hybrid_sha: self.remote_sha(&hybrid)?,
            fast_sha: self.remote_sha(&fast)?,
            slow_sha: self.remote_sha(&slow)?,
            hybrid,
            fast,
            slow,
        })
    }

    fn candidate_provenance(&self) -> Result<CandidateProvenance, Box<dyn Error>> {
        let artifact = self.remote_bin(PRODUCTION_NAME);
        Ok(CandidateProvenance {
            detector_id: CANDIDATE_ID.to_string(),
            artifact_sha: self.remote_sha(&artifact)?,
            artifact,
        })
    }

    fn run_manifest(&self, spec: DetectorSpec) -> Result<ManifestReport, Box<dyn Error>> {
        self.remote_exec(&["mkdir".into(), "-p".into(), self.out.clone()])?;
        let manifest_path = format!("{}/stills/manifest.csv", self.base);
        let manifest = self.remote_output(&["cat".into(), manifest_path.clone()])?;
        let identity = self.detector_identity(spec)?;
        let mut rows = Vec::new();

        for (index, line) in manifest.lines().enumerate() {
            if index == 0 || line.trim().is_empty() {
                continue;
            }
            let fields = line
                .trim_end_matches('\r')
                .split(',')
                .map(str::to_string)
                .collect::<Vec<_>>();
            if fields.len() < 7 {
                return Err(format!("bad manifest row: {line}").into());
            }
            let label = fields[0].clone();
            let width = fields[2].parse::<u32>()?;
            let height = fields[3].parse::<u32>()?;
            let expected_min = fields[4].parse::<usize>()?;
            let expected_max = fields[5].parse::<usize>()?;
            let raw = format!("{}/stills/{}", self.base, fields[6]);
            let result = self.run_remote_raw(spec, &raw, width, height, "apriltag16h5", &label)?;
            let status = if result.detections < expected_min {
                "LOW"
            } else if result.detections > expected_max {
                "HIGH"
            } else {
                "OK"
            };
            rows.push(ManifestRow {
                label,
                detections: result.detections,
                status: status.to_string(),
                total_us: result.total_us,
                id_diagnostics: IdDiagnostics::from_ids_csv(&result.ids),
                spatial_diagnostics: SpatialDuplicateDiagnostics::from_result(&result),
                ids: result.ids,
            });
        }

        Ok(ManifestReport {
            identity,
            manifest: manifest_path,
            summary_csv: self.write_manifest_summary(&rows)?,
            rows,
        })
    }

    fn run_local_raw(
        &self,
        spec: DetectorSpec,
        request: &RawRequest,
    ) -> Result<RawReport, Box<dyn Error>> {
        if !request.raw.is_file() {
            return Err(format!("raw file is not readable: {}", request.raw.display()).into());
        }
        self.remote_exec(&["mkdir".into(), "-p".into(), self.out.clone()])?;
        let remote_raw = format!(
            "{}/{}",
            self.out,
            request
                .raw
                .file_name()
                .and_then(OsStr::to_str)
                .unwrap_or("capture.gray.raw")
        );
        self.scp_to_remote(&request.raw, &remote_raw)?;
        let name = sanitize_name(
            request
                .raw
                .file_stem()
                .and_then(OsStr::to_str)
                .unwrap_or("capture"),
        );
        let identity = self.detector_identity(spec)?;
        let result = self.run_remote_raw(
            spec,
            &remote_raw,
            request.width,
            request.height,
            &request.dictionary,
            &name,
        )?;
        Ok(RawReport {
            identity,
            raw: remote_raw,
            width: request.width,
            height: request.height,
            dictionary: request.dictionary.clone(),
            result,
        })
    }

    fn run_remote_raw(
        &self,
        spec: DetectorSpec,
        raw: &str,
        width: u32,
        height: u32,
        dictionary: &str,
        name: &str,
    ) -> Result<DetectorResult, Box<dyn Error>> {
        let total_csv = format!("{}/{}_total.csv", self.out, sanitize_name(name));
        let detections_csv = format!("{}/{}_detections.csv", self.out, sanitize_name(name));
        let args = self.detector_args(
            spec,
            raw,
            width,
            height,
            dictionary,
            &total_csv,
            &detections_csv,
        );
        self.remote_exec(&args)?;
        let total = self.remote_output(&["cat".into(), total_csv.clone()])?;
        let detections = self.remote_output(&["cat".into(), detections_csv.clone()])?;
        let total_fields = csv_second_row(&total)?;
        let detection_fields = csv_second_row(&detections)?;
        Ok(DetectorResult {
            total_us: parse_field(&total_fields, 1, "total_us")?,
            summary_detections: parse_field(&total_fields, 2, "summary_detections")?,
            detections: parse_field(&detection_fields, 1, "detections")?,
            ids: detection_fields.get(2).cloned().unwrap_or_default(),
            corners: detection_fields.get(5).cloned().unwrap_or_default(),
            total_csv,
            detections_csv,
        })
    }

    fn write_manifest_summary(&self, rows: &[ManifestRow]) -> Result<String, Box<dyn Error>> {
        let path = format!("{}/manifest_summary.csv", self.out);
        let mut csv = String::from(
            "image,got,status,total_us,id_unique,id_duplicate_count,duplicate_ids,same_region_duplicate_pair_count,same_region_duplicate_ids,repeated_distinct_id_pair_count,repeated_distinct_ids,observed_id_gaps,ids\n",
        );
        for row in rows {
            csv.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
                row.label,
                row.detections,
                row.status,
                row.total_us,
                row.id_diagnostics.unique_count,
                row.id_diagnostics.duplicate_count,
                row.id_diagnostics.duplicate_ids_csv(),
                row.spatial_diagnostics.same_region_pair_count,
                row.spatial_diagnostics.same_region_ids_csv(),
                row.spatial_diagnostics.repeated_distinct_pair_count,
                row.spatial_diagnostics.repeated_distinct_ids_csv(),
                row.id_diagnostics.observed_gaps_csv(),
                row.ids
            ));
        }
        self.write_remote_file(&path, csv.as_bytes())?;
        Ok(path)
    }

    fn remote_bin(&self, name: &str) -> String {
        format!("{}/bin/{name}", self.base)
    }

    fn detector_identity(&self, spec: DetectorSpec) -> Result<DetectorIdentity, Box<dyn Error>> {
        Ok(match spec {
            DetectorSpec::ReferenceOracle => DetectorIdentity::ReferenceOracle(self.provenance()?),
            DetectorSpec::DeployableCandidateV0 => {
                DetectorIdentity::DeployableCandidate(self.candidate_provenance()?)
            }
            DetectorSpec::DeployableFastCandidateV1 => {
                DetectorIdentity::DeployableCandidate(self.fast_candidate_provenance()?)
            }
        })
    }

    fn fast_candidate_provenance(&self) -> Result<CandidateProvenance, Box<dyn Error>> {
        let artifact = self.remote_bin(PRODUCTION_NAME);
        Ok(CandidateProvenance {
            detector_id: FAST_CANDIDATE_ID.to_string(),
            artifact_sha: self.remote_sha(&artifact)?,
            artifact,
        })
    }

    fn detector_args(
        &self,
        spec: DetectorSpec,
        raw: &str,
        width: u32,
        height: u32,
        dictionary: &str,
        total_csv: &str,
        detections_csv: &str,
    ) -> Vec<String> {
        match spec {
            DetectorSpec::ReferenceOracle => blessed_detector_args(
                &self.remote_bin(HYBRID_NAME),
                raw,
                width,
                height,
                dictionary,
                total_csv,
                detections_csv,
            ),
            DetectorSpec::DeployableCandidateV0 => candidate_detector_args(
                &self.remote_bin(PRODUCTION_NAME),
                raw,
                width,
                height,
                dictionary,
                total_csv,
                detections_csv,
            ),
            DetectorSpec::DeployableFastCandidateV1 => fast_candidate_detector_args(
                &self.remote_bin(PRODUCTION_NAME),
                raw,
                width,
                height,
                dictionary,
                total_csv,
                detections_csv,
            ),
        }
    }

    fn remote_sha(&self, path: &str) -> Result<String, Box<dyn Error>> {
        let output = self.remote_output(&["sha256sum".into(), path.into()])?;
        output
            .split_whitespace()
            .next()
            .map(str::to_string)
            .ok_or_else(|| format!("sha256sum returned no hash for {path}").into())
    }

    fn remote_exec(&self, args: &[String]) -> Result<(), Box<dyn Error>> {
        let status = self.ssh_command(args).stdout(Stdio::null()).status()?;
        if !status.success() {
            return Err(format!("remote command failed with status {status}: {args:?}").into());
        }
        Ok(())
    }

    fn write_remote_file(&self, remote: &str, bytes: &[u8]) -> Result<(), Box<dyn Error>> {
        let remote_command = format!("cat > {}", shell_quote(remote));
        let mut child = Command::new("sshpass")
            .arg("-p")
            .arg("root")
            .arg("ssh")
            .args(ssh_options())
            .arg(&self.host)
            .arg(remote_command)
            .stdin(Stdio::piped())
            .spawn()?;
        child
            .stdin
            .as_mut()
            .ok_or("failed to open ssh stdin")?
            .write_all(bytes)?;
        let status = child.wait()?;
        if !status.success() {
            return Err(format!("remote write failed with status {status}: {remote}").into());
        }
        Ok(())
    }

    fn remote_output(&self, args: &[String]) -> Result<String, Box<dyn Error>> {
        let output = self.ssh_command(args).output()?;
        if !output.status.success() {
            return Err(format!(
                "remote command failed with status {}: {}\n{}",
                output.status,
                args.join(" "),
                String::from_utf8_lossy(&output.stderr)
            )
            .into());
        }
        Ok(String::from_utf8(output.stdout)?)
    }

    fn ssh_command(&self, remote_args: &[String]) -> Command {
        let mut command = Command::new("sshpass");
        command
            .arg("-p")
            .arg("root")
            .arg("ssh")
            .args(ssh_options())
            .arg(&self.host)
            .arg(
                remote_args
                    .iter()
                    .map(|arg| shell_quote(arg))
                    .collect::<Vec<_>>()
                    .join(" "),
            )
            .stderr(Stdio::inherit());
        command
    }

    fn scp_to_remote(&self, local: &Path, remote: &str) -> Result<(), Box<dyn Error>> {
        let destination = format!("{}:{remote}", self.host);
        let status = Command::new("sshpass")
            .arg("-p")
            .arg("root")
            .arg("scp")
            .args(ssh_options())
            .arg(local)
            .arg(destination)
            .status()?;
        if !status.success() {
            return Err(format!("scp failed with status {status}").into());
        }
        Ok(())
    }
}

#[derive(Debug)]
struct Provenance {
    hybrid: String,
    hybrid_sha: String,
    fast: String,
    fast_sha: String,
    slow: String,
    slow_sha: String,
}

enum DetectorIdentity {
    ReferenceOracle(Provenance),
    DeployableCandidate(CandidateProvenance),
}

impl DetectorIdentity {
    fn render(&self) -> String {
        match self {
            Self::ReferenceOracle(provenance) => provenance.render(),
            Self::DeployableCandidate(provenance) => provenance.render(),
        }
    }
}

struct CandidateProvenance {
    detector_id: String,
    artifact: String,
    artifact_sha: String,
}

impl CandidateProvenance {
    fn render(&self) -> String {
        format!(
            "DETECTOR_ID={}\nmode={CANDIDATE_MODE}\nrole=deployable_candidate\ndeployable=true\npolicy=single_artifact\npolicy=uniform_args\npolicy=no_filename_logic\npolicy=no_manifest_logic\npolicy=no_expected_count_logic\npolicy=no_resolution_branching\npolicy=no_wrapper_routing\nartifact={}\nartifact_sha={}\nprofile=cm5-universal-3000\n",
            self.detector_id, self.artifact, self.artifact_sha
        )
    }
}

impl Provenance {
    fn render(&self) -> String {
        format!(
            "DETECTOR_ID={DETECTOR_ID}\nmode={MODE}\nrole=reference_oracle\ndeployable=false\npolicy_violation=filename_dependent_behavior\npolicy_violation=resolution_dependent_behavior\npolicy_violation=manifest_aware_behavior\npolicy_violation=unbounded_slow_fallback_tail\nhybrid={}\nhybrid_sha={}\nfast={}\nfast_sha={}\nslow={}\nslow_sha={}\n",
            self.hybrid, self.hybrid_sha, self.fast, self.fast_sha, self.slow, self.slow_sha
        )
    }
}

struct RawReport {
    identity: DetectorIdentity,
    raw: String,
    width: u32,
    height: u32,
    dictionary: String,
    result: DetectorResult,
}

impl RawReport {
    fn render(&self) -> String {
        format!(
            "{}raw={}\nwidth={}\nheight={}\ndictionary={}\n{}",
            self.identity.render(),
            self.raw,
            self.width,
            self.height,
            self.dictionary,
            self.result.render()
        )
    }
}

struct ManifestReport {
    identity: DetectorIdentity,
    manifest: String,
    summary_csv: String,
    rows: Vec<ManifestRow>,
}

impl ManifestReport {
    fn render(&self) -> String {
        let mut totals = self.rows.iter().map(|row| row.total_us).collect::<Vec<_>>();
        totals.sort_unstable();
        let count = self.rows.len();
        let ok = self.rows.iter().filter(|row| row.status == "OK").count();
        let low = self.rows.iter().filter(|row| row.status == "LOW").count();
        let high = self.rows.iter().filter(|row| row.status == "HIGH").count();
        let duplicate_id_rows = self
            .rows
            .iter()
            .filter(|row| row.id_diagnostics.has_duplicate_ids())
            .count();
        let observed_gap_rows = self
            .rows
            .iter()
            .filter(|row| row.id_diagnostics.has_observed_gaps())
            .count();
        let count_ok_duplicate_id_rows = self
            .rows
            .iter()
            .filter(|row| row.status == "OK" && row.id_diagnostics.has_duplicate_ids())
            .count();
        let same_region_duplicate_rows = self
            .rows
            .iter()
            .filter(|row| row.spatial_diagnostics.has_same_region_duplicates())
            .count();
        let repeated_distinct_id_rows = self
            .rows
            .iter()
            .filter(|row| row.spatial_diagnostics.has_repeated_distinct_ids())
            .count();
        let detections = self.rows.iter().map(|row| row.detections).sum::<usize>();
        let sum_us = totals.iter().sum::<u128>();
        let avg_ms = if count == 0 {
            0.0
        } else {
            sum_us as f64 / count as f64 / 1000.0
        };
        let p50 = percentile_us(&totals, 0.50) as f64 / 1000.0;
        let p95 = percentile_us(&totals, 0.95) as f64 / 1000.0;
        let max = totals.last().copied().unwrap_or(0) as f64 / 1000.0;

        format!(
            "{}manifest={}\nstills={count}\nok={ok}\nlow={low}\nhigh={high}\ndetections={detections}\nid_duplicate_rows={duplicate_id_rows}\nsame_region_duplicate_rows={same_region_duplicate_rows}\nrepeated_distinct_id_rows={repeated_distinct_id_rows}\nid_observed_gap_rows={observed_gap_rows}\ncount_ok_duplicate_id_rows={count_ok_duplicate_id_rows}\navg_ms={avg_ms:.3}\np50_ms={p50:.3}\np95_ms={p95:.3}\nmax_ms={max:.3}\nsummary_csv={}\n",
            self.identity.render(),
            self.manifest,
            self.summary_csv
        )
    }
}

struct ManifestRow {
    label: String,
    detections: usize,
    status: String,
    total_us: u128,
    id_diagnostics: IdDiagnostics,
    spatial_diagnostics: SpatialDuplicateDiagnostics,
    ids: String,
}

struct IdDiagnostics {
    unique_count: usize,
    duplicate_count: usize,
    duplicate_ids: Vec<u32>,
    observed_gaps: Vec<u32>,
}

impl IdDiagnostics {
    fn from_ids_csv(ids: &str) -> Self {
        let mut counts = BTreeMap::<u32, usize>::new();
        for field in ids.split(';') {
            let field = field.trim();
            if field.is_empty() {
                continue;
            }
            if let Ok(id) = field.parse::<u32>() {
                *counts.entry(id).or_insert(0) += 1;
            }
        }

        let ids = counts.keys().copied().collect::<BTreeSet<_>>();
        let duplicate_ids = counts
            .iter()
            .filter_map(|(&id, &count)| (count > 1).then_some(id))
            .collect::<Vec<_>>();
        let duplicate_count = counts
            .values()
            .map(|&count| count.saturating_sub(1))
            .sum::<usize>();

        let mut observed_gaps = Vec::new();
        if let (Some(min_id), Some(max_id)) = (ids.first().copied(), ids.last().copied()) {
            for id in min_id..=max_id {
                if !ids.contains(&id) {
                    observed_gaps.push(id);
                }
            }
        }

        Self {
            unique_count: ids.len(),
            duplicate_count,
            duplicate_ids,
            observed_gaps,
        }
    }

    fn has_duplicate_ids(&self) -> bool {
        self.duplicate_count > 0
    }

    fn has_observed_gaps(&self) -> bool {
        !self.observed_gaps.is_empty()
    }

    fn duplicate_ids_csv(&self) -> String {
        ids_to_semicolon_csv(&self.duplicate_ids)
    }

    fn observed_gaps_csv(&self) -> String {
        ids_to_semicolon_csv(&self.observed_gaps)
    }
}

#[derive(Clone, Copy)]
struct DetectionQuad {
    id: u32,
    bbox: BBox,
}

#[derive(Clone, Copy)]
struct BBox {
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
}

struct SpatialDuplicateDiagnostics {
    same_region_pair_count: usize,
    same_region_ids: Vec<u32>,
    repeated_distinct_pair_count: usize,
    repeated_distinct_ids: Vec<u32>,
}

impl SpatialDuplicateDiagnostics {
    const SAME_REGION_MIN_OVERLAP: f64 = 0.45;

    fn from_result(result: &DetectorResult) -> Self {
        let quads = parse_detection_quads(&result.ids, &result.corners);
        let mut same_region_pair_count = 0usize;
        let mut same_region_ids = BTreeSet::<u32>::new();
        let mut repeated_distinct_pair_count = 0usize;
        let mut repeated_distinct_ids = BTreeSet::<u32>::new();

        for i in 0..quads.len() {
            for j in (i + 1)..quads.len() {
                let a = quads[i];
                let b = quads[j];
                if a.id != b.id {
                    continue;
                }
                if a.bbox.overlap_over_min_area(b.bbox) >= Self::SAME_REGION_MIN_OVERLAP {
                    same_region_pair_count += 1;
                    same_region_ids.insert(a.id);
                } else {
                    repeated_distinct_pair_count += 1;
                    repeated_distinct_ids.insert(a.id);
                }
            }
        }

        Self {
            same_region_pair_count,
            same_region_ids: same_region_ids.into_iter().collect(),
            repeated_distinct_pair_count,
            repeated_distinct_ids: repeated_distinct_ids.into_iter().collect(),
        }
    }

    fn has_same_region_duplicates(&self) -> bool {
        self.same_region_pair_count > 0
    }

    fn has_repeated_distinct_ids(&self) -> bool {
        self.repeated_distinct_pair_count > 0
    }

    fn same_region_ids_csv(&self) -> String {
        ids_to_semicolon_csv(&self.same_region_ids)
    }

    fn repeated_distinct_ids_csv(&self) -> String {
        ids_to_semicolon_csv(&self.repeated_distinct_ids)
    }
}

impl BBox {
    fn from_corners(corners: &str) -> Option<Self> {
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        let mut count = 0usize;

        for point in corners.split('|') {
            let (x, y) = point.split_once(':')?;
            let x = x.parse::<f64>().ok()?;
            let y = y.parse::<f64>().ok()?;
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
            count += 1;
        }

        (count == 4 && max_x > min_x && max_y > min_y).then_some(Self {
            min_x,
            min_y,
            max_x,
            max_y,
        })
    }

    fn area(self) -> f64 {
        ((self.max_x - self.min_x).max(0.0)) * ((self.max_y - self.min_y).max(0.0))
    }

    fn overlap_over_min_area(self, other: Self) -> f64 {
        let min_x = self.min_x.max(other.min_x);
        let min_y = self.min_y.max(other.min_y);
        let max_x = self.max_x.min(other.max_x);
        let max_y = self.max_y.min(other.max_y);
        let intersection = ((max_x - min_x).max(0.0)) * ((max_y - min_y).max(0.0));
        if intersection <= 0.0 {
            return 0.0;
        }
        let min_area = self.area().min(other.area()).max(1.0);
        intersection / min_area
    }
}

fn parse_detection_quads(ids: &str, corners: &str) -> Vec<DetectionQuad> {
    ids.split(';')
        .zip(corners.split(';'))
        .filter_map(|(id, corners)| {
            let id = id.trim().parse::<u32>().ok()?;
            let bbox = BBox::from_corners(corners.trim())?;
            Some(DetectionQuad { id, bbox })
        })
        .collect()
}

struct DetectorResult {
    total_us: u128,
    summary_detections: usize,
    detections: usize,
    ids: String,
    corners: String,
    total_csv: String,
    detections_csv: String,
}

impl DetectorResult {
    fn render(&self) -> String {
        format!(
            "total_us={}\nsummary_detections={}\ndetections={}\nids={}\ntotal_csv={}\ndetections_csv={}\n",
            self.total_us,
            self.summary_detections,
            self.detections,
            self.ids,
            self.total_csv,
            self.detections_csv
        )
    }
}

fn blessed_detector_args(
    hybrid: &str,
    raw: &str,
    width: u32,
    height: u32,
    dictionary: &str,
    total_csv: &str,
    detections_csv: &str,
) -> Vec<String> {
    [
        "chrt",
        "-f",
        "1",
        "env",
        "RAYON_NUM_THREADS=2",
        hybrid,
        "--raw-gray",
        raw,
        "--width",
        &width.to_string(),
        "--height",
        &height.to_string(),
        "--dictionary",
        dictionary,
        "--profile",
        "cm5-universal-3000",
        "--disable-weak-rescue",
        "--weak-rescue-detection-lattice-direct",
        "--weak-rescue-detection-lattice-max-quads",
        "128",
        "--weak-rescue-detection-lattice-min-seeds",
        "3",
        "--min-height",
        "10",
        "--min-area",
        "340",
        "--min-extent-percent",
        "4",
        "--total-only",
        "--csv",
        total_csv,
        "--detections-csv",
        detections_csv,
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn candidate_detector_args(
    artifact: &str,
    raw: &str,
    width: u32,
    height: u32,
    dictionary: &str,
    total_csv: &str,
    detections_csv: &str,
) -> Vec<String> {
    [
        "chrt",
        "-f",
        "1",
        "env",
        "RAYON_NUM_THREADS=2",
        artifact,
        "--raw-gray",
        raw,
        "--width",
        &width.to_string(),
        "--height",
        &height.to_string(),
        "--dictionary",
        dictionary,
        "--profile",
        "cm5-universal-3000",
        "--total-only",
        "--csv",
        total_csv,
        "--detections-csv",
        detections_csv,
        "--require-production-comparable",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn fast_candidate_detector_args(
    artifact: &str,
    raw: &str,
    width: u32,
    height: u32,
    dictionary: &str,
    total_csv: &str,
    detections_csv: &str,
) -> Vec<String> {
    candidate_detector_args(
        artifact,
        raw,
        width,
        height,
        dictionary,
        total_csv,
        detections_csv,
    )
}

fn csv_second_row(csv: &str) -> Result<Vec<String>, Box<dyn Error>> {
    csv.lines()
        .nth(1)
        .map(|line| line.split(',').map(str::to_string).collect())
        .ok_or_else(|| "CSV has no data row".into())
}

fn parse_field<T: std::str::FromStr>(
    fields: &[String],
    index: usize,
    name: &str,
) -> Result<T, Box<dyn Error>>
where
    T::Err: Error + 'static,
{
    fields
        .get(index)
        .ok_or_else(|| format!("missing CSV field {name}"))?
        .parse::<T>()
        .map_err(Into::into)
}

fn percentile_us(sorted: &[u128], percentile: f64) -> u128 {
    if sorted.is_empty() {
        return 0;
    }
    let index = ((sorted.len() as f64 * percentile).ceil() as usize)
        .saturating_sub(1)
        .min(sorted.len() - 1);
    sorted[index]
}

fn ids_to_semicolon_csv(ids: &[u32]) -> String {
    ids.iter().map(u32::to_string).collect::<Vec<_>>().join(";")
}

fn meta_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (candidate, value) = line.split_once('=')?;
        (candidate.trim() == key).then(|| value.trim().to_string())
    })
}

fn required_meta_value(text: &str, key: &str) -> Result<String, Box<dyn Error>> {
    meta_value(text, key).ok_or_else(|| format!("metadata missing `{key}`").into())
}

fn validate_dictionary(value: &str) -> Result<(), Box<dyn Error>> {
    match value {
        "apriltag16h5" | "apriltag36h11" => Ok(()),
        _ => Err(format!("unsupported dictionary `{value}`").into()),
    }
}

fn sanitize_name(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

fn shell_quote(value: &str) -> String {
    if value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '/' | '.' | '_' | '-' | '=' | ':'))
    {
        return value.to_string();
    }
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn ssh_options() -> [&'static str; 8] {
    [
        "-o",
        "ConnectTimeout=10",
        "-o",
        "PreferredAuthentications=password",
        "-o",
        "PubkeyAuthentication=no",
        "-o",
        "StrictHostKeyChecking=no",
    ]
}

fn print_usage() {
    println!(
        "Usage:\n  cargo run -p eidos-benches --bin detector_manager -- provenance\n  cargo run -p eidos-benches --bin detector_manager -- manifest\n  cargo run -p eidos-benches --bin detector_manager -- candidate-provenance\n  cargo run -p eidos-benches --bin detector_manager -- candidate-manifest\n  cargo run -p eidos-benches --bin detector_manager -- fast-candidate-manifest\n  cargo run -p eidos-benches --bin detector_manager -- meta PATH.txt\n  cargo run -p eidos-benches --bin detector_manager -- raw PATH --width W --height H [--dictionary apriltag16h5]\n  cargo run -p eidos-benches --bin detector_manager -- oracle-meta PATH.txt\n  cargo run -p eidos-benches --bin detector_manager -- oracle-raw PATH --width W --height H [--dictionary apriltag16h5]\n\nraw/meta run DETECTOR_ID={FAST_CANDIDATE_ID}. oracle-raw/oracle-meta are reference-only and nondeployable: DETECTOR_ID={DETECTOR_ID}, mode={MODE}, deployable=false."
    );
}
