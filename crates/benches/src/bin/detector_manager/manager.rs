use super::reports::*;
use super::*;
use std::{
    error::Error,
    ffi::OsStr,
    io::Write,
    path::Path,
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

pub(super) struct DetectorManager {
    host: String,
    base: String,
    out: String,
}

impl DetectorManager {
    pub(super) fn new(host: String, base: String, out: Option<String>) -> Self {
        let out = out.unwrap_or_else(|| {
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_secs())
                .unwrap_or(0);
            format!("{base}/metrics/detector_manager_{timestamp}")
        });
        Self { host, base, out }
    }

    pub(super) fn provenance(&self) -> Result<Provenance, Box<dyn Error>> {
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

    pub(super) fn candidate_provenance(&self) -> Result<CandidateProvenance, Box<dyn Error>> {
        let artifact = self.remote_bin(PRODUCTION_NAME);
        Ok(CandidateProvenance {
            detector_id: CANDIDATE_ID.to_string(),
            artifact_sha: self.remote_sha(&artifact)?,
            artifact,
        })
    }

    pub(super) fn run_manifest(
        &self,
        spec: DetectorSpec,
    ) -> Result<ManifestReport, Box<dyn Error>> {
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

    pub(super) fn run_local_raw(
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
            RemoteDetectorRequest {
                raw,
                width,
                height,
                dictionary,
                total_csv: &total_csv,
                detections_csv: &detections_csv,
            },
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

    fn detector_args(&self, spec: DetectorSpec, request: RemoteDetectorRequest<'_>) -> Vec<String> {
        match spec {
            DetectorSpec::ReferenceOracle => {
                blessed_detector_args(&self.remote_bin(HYBRID_NAME), request)
            }
            DetectorSpec::DeployableCandidateV0 => {
                candidate_detector_args(&self.remote_bin(PRODUCTION_NAME), request)
            }
            DetectorSpec::DeployableFastCandidateV1 => {
                fast_candidate_detector_args(&self.remote_bin(PRODUCTION_NAME), request)
            }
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
