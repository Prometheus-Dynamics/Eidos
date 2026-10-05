//! Reference detections and the per-stage loss accounting.
//!
//! The reference CSV has a header row naming at least `frame`, `id` and the
//! corners `x0,y0,x1,y1,x2,y2,x3,y3` (other columns are ignored), one row per
//! detection. A detection matches a reference tag when the ids agree and the
//! quad centres are closer than [`MATCH_RADIUS_RATE`] of the reference's mean
//! side length.

use std::{collections::HashMap, fs, path::Path};

use super::BoxResult;

pub(crate) type Corners = [[f32; 2]; 4];

/// Centre distance, as a fraction of the reference tag's mean side, below
/// which a quad or detection is "at" the tag.
pub(crate) const MATCH_RADIUS_RATE: f32 = 0.35;

#[derive(Clone, Copy, Debug)]
pub(crate) struct ReferenceTag {
    pub(crate) id: u32,
    pub(crate) corners: Corners,
    pub(crate) centre: [f32; 2],
    pub(crate) side: f32,
}

impl ReferenceTag {
    fn new(id: u32, corners: Corners) -> Self {
        Self {
            id,
            corners,
            centre: centre(&corners),
            side: mean_side(&corners),
        }
    }

    /// Whether `corners` is centred on this tag.
    pub(crate) fn near(&self, corners: &Corners) -> bool {
        distance(centre(corners), self.centre) < MATCH_RADIUS_RATE * self.side
    }
}

/// Reference tags by frame index.
pub(crate) fn load_reference_csv(path: &Path) -> BoxResult<HashMap<usize, Vec<ReferenceTag>>> {
    let text = fs::read_to_string(path)?;
    let mut lines = text.lines();
    let header: Vec<&str> = lines
        .next()
        .ok_or("reference CSV is empty")?
        .split(',')
        .map(str::trim)
        .collect();
    let column = |name: &str| {
        header
            .iter()
            .position(|field| *field == name)
            .ok_or_else(|| format!("reference CSV has no `{name}` column"))
    };
    let frame_col = column("frame")?;
    let id_col = column("id")?;
    let mut corner_cols = [0usize; 8];
    for (i, col) in corner_cols.iter_mut().enumerate() {
        let axis = if i % 2 == 0 { "x" } else { "y" };
        *col = column(&format!("{axis}{}", i / 2))?;
    }
    let mut out: HashMap<usize, Vec<ReferenceTag>> = HashMap::new();
    for (row, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        let field = |col: usize| {
            fields
                .get(col)
                .copied()
                .ok_or_else(|| format!("reference row {} is short", row + 2))
        };
        let frame: usize = field(frame_col)?.parse()?;
        let id: u32 = field(id_col)?.parse()?;
        let mut corners = [[0.0f32; 2]; 4];
        for (i, col) in corner_cols.iter().enumerate() {
            corners[i / 2][i % 2] = field(*col)?.parse()?;
        }
        out.entry(frame)
            .or_default()
            .push(ReferenceTag::new(id, corners));
    }
    Ok(out)
}

/// Where a reference tag was lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Loss {
    /// No candidate quad is centred on the tag.
    NoQuad,
    /// A quad is centred on it, but none decodes.
    NoDecode,
    /// A quad on it decodes, but only to other ids.
    WrongId,
    /// It decodes to its id, and validation rejects every such decode.
    Rejected,
}

impl Loss {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::NoQuad => "no_quad",
            Self::NoDecode => "decode_failure",
            Self::WrongId => "decode_wrong_id",
            Self::Rejected => "validation_rejected",
        }
    }
}

pub(crate) fn centre(corners: &Corners) -> [f32; 2] {
    [
        (corners[0][0] + corners[1][0] + corners[2][0] + corners[3][0]) * 0.25,
        (corners[0][1] + corners[1][1] + corners[2][1] + corners[3][1]) * 0.25,
    ]
}

pub(crate) fn mean_side(corners: &Corners) -> f32 {
    (0..4)
        .map(|i| distance(corners[i], corners[(i + 1) % 4]))
        .sum::<f32>()
        / 4.0
}

pub(crate) fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Mean corner distance between `corners` and `reference` after the cyclic
/// shift that aligns them best (decoders report corners in candidate order).
pub(crate) fn mean_corner_error(corners: &Corners, reference: &Corners) -> f32 {
    (0..4)
        .map(|shift| {
            (0..4)
                .map(|i| distance(corners[(i + shift) % 4], reference[i]))
                .sum::<f32>()
                / 4.0
        })
        .fold(f32::INFINITY, f32::min)
}
