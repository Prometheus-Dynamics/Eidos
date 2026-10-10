use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug)]
pub(super) struct Provenance {
    pub(super) hybrid: String,
    pub(super) hybrid_sha: String,
    pub(super) fast: String,
    pub(super) fast_sha: String,
    pub(super) slow: String,
    pub(super) slow_sha: String,
}

pub(super) enum DetectorIdentity {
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

pub(super) struct CandidateProvenance {
    pub(super) detector_id: String,
    pub(super) artifact: String,
    pub(super) artifact_sha: String,
}

#[derive(Clone, Copy)]
pub(super) struct RemoteDetectorRequest<'a> {
    pub(super) raw: &'a str,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) dictionary: &'a str,
    pub(super) total_csv: &'a str,
    pub(super) detections_csv: &'a str,
}

impl CandidateProvenance {
    pub(super) fn render(&self) -> String {
        format!(
            "DETECTOR_ID={}\nmode={CANDIDATE_MODE}\nrole=deployable_candidate\ndeployable=true\npolicy=single_artifact\npolicy=uniform_args\npolicy=no_filename_logic\npolicy=no_manifest_logic\npolicy=no_expected_count_logic\npolicy=no_resolution_branching\npolicy=no_wrapper_routing\nartifact={}\nartifact_sha={}\nprofile=cm5-universal-3000\n",
            self.detector_id, self.artifact, self.artifact_sha
        )
    }
}

impl Provenance {
    pub(super) fn render(&self) -> String {
        format!(
            "DETECTOR_ID={DETECTOR_ID}\nmode={MODE}\nrole=reference_oracle\ndeployable=false\npolicy_violation=filename_dependent_behavior\npolicy_violation=resolution_dependent_behavior\npolicy_violation=manifest_aware_behavior\npolicy_violation=unbounded_slow_fallback_tail\nhybrid={}\nhybrid_sha={}\nfast={}\nfast_sha={}\nslow={}\nslow_sha={}\n",
            self.hybrid, self.hybrid_sha, self.fast, self.fast_sha, self.slow, self.slow_sha
        )
    }
}

pub(super) struct RawReport {
    pub(super) identity: DetectorIdentity,
    pub(super) raw: String,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) dictionary: String,
    pub(super) result: DetectorResult,
}

impl RawReport {
    pub(super) fn render(&self) -> String {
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

pub(super) struct ManifestReport {
    pub(super) identity: DetectorIdentity,
    pub(super) manifest: String,
    pub(super) summary_csv: String,
    pub(super) rows: Vec<ManifestRow>,
}

impl ManifestReport {
    pub(super) fn render(&self) -> String {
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

pub(super) struct ManifestRow {
    pub(super) label: String,
    pub(super) detections: usize,
    pub(super) status: String,
    pub(super) total_us: u128,
    pub(super) id_diagnostics: IdDiagnostics,
    pub(super) spatial_diagnostics: SpatialDuplicateDiagnostics,
    pub(super) ids: String,
}

pub(super) struct IdDiagnostics {
    pub(super) unique_count: usize,
    pub(super) duplicate_count: usize,
    duplicate_ids: Vec<u32>,
    observed_gaps: Vec<u32>,
}

impl IdDiagnostics {
    pub(super) fn from_ids_csv(ids: &str) -> Self {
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

    pub(super) fn has_duplicate_ids(&self) -> bool {
        self.duplicate_count > 0
    }

    pub(super) fn has_observed_gaps(&self) -> bool {
        !self.observed_gaps.is_empty()
    }

    pub(super) fn duplicate_ids_csv(&self) -> String {
        ids_to_semicolon_csv(&self.duplicate_ids)
    }

    pub(super) fn observed_gaps_csv(&self) -> String {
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

pub(super) struct SpatialDuplicateDiagnostics {
    pub(super) same_region_pair_count: usize,
    same_region_ids: Vec<u32>,
    pub(super) repeated_distinct_pair_count: usize,
    repeated_distinct_ids: Vec<u32>,
}

impl SpatialDuplicateDiagnostics {
    const SAME_REGION_MIN_OVERLAP: f64 = 0.45;

    pub(super) fn from_result(result: &DetectorResult) -> Self {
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

    pub(super) fn has_same_region_duplicates(&self) -> bool {
        self.same_region_pair_count > 0
    }

    pub(super) fn has_repeated_distinct_ids(&self) -> bool {
        self.repeated_distinct_pair_count > 0
    }

    pub(super) fn same_region_ids_csv(&self) -> String {
        ids_to_semicolon_csv(&self.same_region_ids)
    }

    pub(super) fn repeated_distinct_ids_csv(&self) -> String {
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

pub(super) struct DetectorResult {
    pub(super) total_us: u128,
    pub(super) summary_detections: usize,
    pub(super) detections: usize,
    pub(super) ids: String,
    pub(super) corners: String,
    pub(super) total_csv: String,
    pub(super) detections_csv: String,
}

impl DetectorResult {
    pub(super) fn render(&self) -> String {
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

pub(super) fn blessed_detector_args(
    hybrid: &str,
    request: RemoteDetectorRequest<'_>,
) -> Vec<String> {
    [
        "chrt",
        "-f",
        "1",
        "env",
        "RAYON_NUM_THREADS=2",
        hybrid,
        "--raw-gray",
        request.raw,
        "--width",
        &request.width.to_string(),
        "--height",
        &request.height.to_string(),
        "--dictionary",
        request.dictionary,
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
        request.total_csv,
        "--detections-csv",
        request.detections_csv,
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

pub(super) fn candidate_detector_args(
    artifact: &str,
    request: RemoteDetectorRequest<'_>,
) -> Vec<String> {
    [
        "chrt",
        "-f",
        "1",
        "env",
        "RAYON_NUM_THREADS=2",
        artifact,
        "--raw-gray",
        request.raw,
        "--width",
        &request.width.to_string(),
        "--height",
        &request.height.to_string(),
        "--dictionary",
        request.dictionary,
        "--profile",
        "cm5-universal-3000",
        "--total-only",
        "--csv",
        request.total_csv,
        "--detections-csv",
        request.detections_csv,
        "--require-production-comparable",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

pub(super) fn fast_candidate_detector_args(
    artifact: &str,
    request: RemoteDetectorRequest<'_>,
) -> Vec<String> {
    candidate_detector_args(artifact, request)
}

pub(super) fn csv_second_row(csv: &str) -> Result<Vec<String>, Box<dyn Error>> {
    csv.lines()
        .nth(1)
        .map(|line| line.split(',').map(str::to_string).collect())
        .ok_or_else(|| "CSV has no data row".into())
}

pub(super) fn parse_field<T: std::str::FromStr>(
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

pub(super) fn meta_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (candidate, value) = line.split_once('=')?;
        (candidate.trim() == key).then(|| value.trim().to_string())
    })
}

pub(super) fn required_meta_value(text: &str, key: &str) -> Result<String, Box<dyn Error>> {
    meta_value(text, key).ok_or_else(|| format!("metadata missing `{key}`").into())
}

pub(super) fn validate_dictionary(value: &str) -> Result<(), Box<dyn Error>> {
    match value {
        "apriltag16h5" | "apriltag36h11" => Ok(()),
        _ => Err(format!("unsupported dictionary `{value}`").into()),
    }
}

pub(super) fn sanitize_name(value: &str) -> String {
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

pub(super) fn shell_quote(value: &str) -> String {
    if value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '/' | '.' | '_' | '-' | '=' | ':'))
    {
        return value.to_string();
    }
    format!("'{}'", value.replace('\'', "'\\''"))
}

pub(super) fn ssh_options() -> [&'static str; 8] {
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

pub(super) fn print_usage() {
    println!(
        "Usage:\n  cargo run -p eidos-benches --bin detector_manager -- provenance\n  cargo run -p eidos-benches --bin detector_manager -- manifest\n  cargo run -p eidos-benches --bin detector_manager -- candidate-provenance\n  cargo run -p eidos-benches --bin detector_manager -- candidate-manifest\n  cargo run -p eidos-benches --bin detector_manager -- fast-candidate-manifest\n  cargo run -p eidos-benches --bin detector_manager -- meta PATH.txt\n  cargo run -p eidos-benches --bin detector_manager -- raw PATH --width W --height H [--dictionary apriltag16h5]\n  cargo run -p eidos-benches --bin detector_manager -- oracle-meta PATH.txt\n  cargo run -p eidos-benches --bin detector_manager -- oracle-raw PATH --width W --height H [--dictionary apriltag16h5]\n\nThe board data root comes from --base DIR or CM5_BASE; the board ssh destination from --host or CM5_HOST.\n\nraw/meta run DETECTOR_ID={FAST_CANDIDATE_ID}. oracle-raw/oracle-meta are reference-only and nondeployable: DETECTOR_ID={DETECTOR_ID}, mode={MODE}, deployable=false."
    );
}
