//! What the refiner's input codes are in light: the table that maps each
//! 8-bit code to linear light before the profiles are interpolated and
//! differenced.
//!
//! Every edge estimator of the refiner (gradient peak, gradient centroid,
//! lobe, blur mid-level, clipping widths) places a blurred step where its
//! gradient balances. Blur and pixel integration happen in light; a
//! gamma-encoded frame bends the ramp before the refiner sees it, and the
//! balance point moves toward the dark side. On rendered sRGB frames the
//! edges sat 0.15-0.19 px inside the tag, so tags read 0.4-1.7 % small; on
//! the same frames in linear light they sat within 0.01 px.
//!
//! Tables hold linear light times `255 * 128` ([`LINEAR_ONE`]): the refiner's
//! luma units (0..=255) with 7 fractional bits, so its thresholds and the
//! fixed-point ranges of its profiles stay what they are on stored codes.

use crate::decode::luma_plane::LinearTable;
use eidos_core::{ColorRange, ColorSpace, MediaFormat};

/// Linear light of white in a [`LinearTable`]: 255 luma units, 7 fractional
/// bits.
pub(crate) const LINEAR_ONE: u16 = 255 << 7;

/// The transfer of the refiner's input: which curve encoded the frame's
/// codes. It describes the input; the default reads it from the frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum InputTransfer {
    /// The frame's colour space: sRGB frames take the sRGB EOTF, BT.709,
    /// BT.2020 and BT.601 frames the BT.709 inverse OETF (the three share it
    /// at 8 bits), and frames of unknown colour space are read as they are.
    /// Limited-range frames map code 16 to black and 235 to white first.
    #[default]
    FromFrame,
    /// Codes proportional to light (a raw sensor's), read as they are.
    Linear,
    /// The sRGB EOTF (IEC 61966-2-1), whatever the frame declares.
    Srgb,
    /// The BT.709 inverse OETF, whatever the frame declares.
    Bt709,
    /// A caller's table, for frames whose curve no colour space names (a
    /// camera's tuned tone curve).
    Table(&'static LinearizationTable),
}

impl InputTransfer {
    /// The table that linearises frames of `format`; `None` for codes read
    /// as they are.
    pub(crate) fn table(&self, format: MediaFormat) -> Option<&LinearTable> {
        let limited = format.range == ColorRange::Limited;
        let srgb = || Some(if limited { &SRGB_LIMITED } else { &SRGB_FULL });
        let bt709 = || Some(if limited { &BT709_LIMITED } else { &BT709_FULL });
        match self {
            Self::FromFrame => match format.color {
                ColorSpace::Srgb => srgb(),
                ColorSpace::Bt709 | ColorSpace::Bt2020 | ColorSpace::Bt601 => bt709(),
                ColorSpace::Unknown => None,
            },
            Self::Linear => None,
            Self::Srgb => srgb(),
            Self::Bt709 => bt709(),
            Self::Table(table) => Some(&table.codes),
        }
    }
}

/// A caller's map from each 8-bit code to relative linear light, checked
/// when it is built: finite, not negative, never decreasing, and white
/// (code 255) brighter than zero. Only its shape matters: it is scaled so
/// code 255 is white. A constant offset (a black-level pedestal) moves no
/// edge, as every edge estimator reads differences.
#[derive(Clone, PartialEq, Eq)]
pub struct LinearizationTable {
    codes: LinearTable,
}

impl LinearizationTable {
    /// The table of `light[code]`, or why it is refused.
    pub fn new(light: &[f32; 256]) -> Result<Self, LinearizationTableError> {
        for (code, &value) in light.iter().enumerate() {
            let code = code as u8;
            if !value.is_finite() {
                return Err(LinearizationTableError::NotFinite { code });
            }
            if value < 0.0 {
                return Err(LinearizationTableError::Negative { code });
            }
            if code > 0 && value < light[usize::from(code) - 1] {
                return Err(LinearizationTableError::Decreasing { code });
            }
        }
        let white = light[255];
        if white <= 0.0 {
            return Err(LinearizationTableError::Dark);
        }
        let scale = f64::from(LINEAR_ONE) / f64::from(white);
        let mut codes = [0u16; 256];
        for (out, &value) in codes.iter_mut().zip(light) {
            // `0 <= value <= white`, so the product is in `0..=LINEAR_ONE`.
            *out = (f64::from(value) * scale + 0.5) as u16;
        }
        Ok(Self {
            codes: LinearTable::new(codes),
        })
    }

    /// The table of an encoding curve given as piecewise-linear knots
    /// `(light, code)`, both in `0..=1` (code 1.0 is 255), light strictly
    /// increasing and code never decreasing: a camera tuning's gamma curve,
    /// or that curve composed with a contrast stretch. Each code takes the
    /// least light the curve encodes to it; codes under the first knot's
    /// take its light, codes over the last knot's its light.
    pub fn from_encode_knots(knots: &[(f32, f32)]) -> Result<Self, LinearizationTableError> {
        if knots.len() < 2 {
            return Err(LinearizationTableError::FewKnots);
        }
        for (k, &(x, y)) in knots.iter().enumerate() {
            let knot = k.min(usize::from(u16::MAX)) as u16;
            if !(x.is_finite() && y.is_finite()) {
                return Err(LinearizationTableError::KnotNotFinite { knot });
            }
            if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
                return Err(LinearizationTableError::KnotOutOfRange { knot });
            }
            if k > 0 && (x <= knots[k - 1].0 || y < knots[k - 1].1) {
                return Err(LinearizationTableError::KnotNotIncreasing { knot });
            }
        }
        let mut light = [0.0f32; 256];
        let mut segment = 0usize;
        for (code, out) in light.iter_mut().enumerate() {
            let y = code as f64 / 255.0;
            // Knots of codes under `y` are passed for good: codes rise.
            while segment + 1 < knots.len() && f64::from(knots[segment + 1].1) < y {
                segment += 1;
            }
            let (x0, y0) = knots[segment];
            let (x0, y0) = (f64::from(x0), f64::from(y0));
            *out = if segment + 1 == knots.len() || y <= y0 {
                x0 as f32
            } else {
                let (x1, y1) = knots[segment + 1];
                let (x1, y1) = (f64::from(x1), f64::from(y1));
                // `y0 < y <= y1`, so the segment rises and the division is safe.
                (x0 + (x1 - x0) * (y - y0) / (y1 - y0)) as f32
            };
        }
        Self::new(&light)
    }

    /// Linear light of each code, white 1.0.
    pub fn light(&self) -> [f32; 256] {
        self.codes
            .lights()
            .map(|v| (f64::from(v) / f64::from(LINEAR_ONE)) as f32)
    }
}

impl core::fmt::Debug for LinearizationTable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let at = |code: usize| f64::from(self.codes.lights()[code]) / f64::from(LINEAR_ONE);
        write!(
            f,
            "LinearizationTable {{ 0: {:.4}, 64: {:.4}, 128: {:.4}, 192: {:.4}, 255: {:.4} }}",
            at(0),
            at(64),
            at(128),
            at(192),
            at(255)
        )
    }
}

/// Why [`LinearizationTable::new`] refused a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinearizationTableError {
    /// The light of `code` is NaN or infinite.
    NotFinite { code: u8 },
    /// The light of `code` is under zero.
    Negative { code: u8 },
    /// `code` is darker than the code before it.
    Decreasing { code: u8 },
    /// White (code 255) has no light.
    Dark,
    /// An encoding curve of fewer than two knots.
    FewKnots,
    /// Knot `knot` is NaN or infinite.
    KnotNotFinite { knot: u16 },
    /// Knot `knot` lies outside `0..=1`.
    KnotOutOfRange { knot: u16 },
    /// Knot `knot`'s light is not past the knot before it, or its code is
    /// under that knot's.
    KnotNotIncreasing { knot: u16 },
}

impl core::fmt::Display for LinearizationTableError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotFinite { code } => write!(f, "linearization table: code {code} is not finite"),
            Self::Negative { code } => write!(f, "linearization table: code {code} is negative"),
            Self::Decreasing { code } => write!(
                f,
                "linearization table: code {code} is darker than code {} (the table must not decrease)",
                code - 1
            ),
            Self::Dark => write!(f, "linearization table: code 255 has no light"),
            Self::FewKnots => write!(f, "encoding curve: fewer than two knots"),
            Self::KnotNotFinite { knot } => write!(f, "encoding curve: knot {knot} is not finite"),
            Self::KnotOutOfRange { knot } => {
                write!(f, "encoding curve: knot {knot} lies outside 0..=1")
            }
            Self::KnotNotIncreasing { knot } => write!(
                f,
                "encoding curve: knot {knot} must have more light than the knot before it and no lower code"
            ),
        }
    }
}

impl core::error::Error for LinearizationTableError {}

/// The sRGB table, for the vector lanes' tests.
#[cfg(all(
    test,
    any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", target_arch = "x86_64")
    )
))]
pub(crate) fn srgb_table() -> &'static LinearTable {
    &SRGB_FULL
}

// The built-in tables, `round(light * LINEAR_ONE)`; the test below derives
// them again.
static SRGB_FULL: LinearTable = LinearTable::new([
    0, 10, 20, 30, 40, 50, 59, 69, 79, 89, 99, 109, 120, 131, 143, 156, 169, 183, 197, 213, 228,
    245, 262, 280, 298, 317, 337, 358, 379, 401, 424, 447, 471, 496, 522, 549, 576, 604, 633, 662,
    693, 724, 756, 789, 822, 857, 892, 928, 965, 1002, 1041, 1081, 1121, 1162, 1204, 1247, 1291,
    1335, 1381, 1428, 1475, 1523, 1572, 1622, 1673, 1725, 1778, 1832, 1887, 1942, 1999, 2057, 2115,
    2175, 2235, 2297, 2359, 2422, 2487, 2552, 2618, 2686, 2754, 2823, 2894, 2965, 3037, 3111, 3185,
    3261, 3337, 3415, 3493, 3573, 3653, 3735, 3818, 3902, 3987, 4073, 4160, 4248, 4337, 4427, 4518,
    4611, 4704, 4799, 4895, 4992, 5089, 5188, 5289, 5390, 5492, 5596, 5700, 5806, 5913, 6021, 6130,
    6241, 6352, 6465, 6579, 6694, 6810, 6927, 7046, 7165, 7286, 7408, 7531, 7656, 7781, 7908, 8036,
    8165, 8296, 8427, 8560, 8694, 8829, 8965, 9103, 9242, 9382, 9523, 9666, 9810, 9955, 10101,
    10249, 10397, 10547, 10699, 10851, 11005, 11160, 11316, 11474, 11633, 11793, 11954, 12117,
    12281, 12446, 12613, 12781, 12950, 13121, 13292, 13465, 13640, 13815, 13992, 14171, 14350,
    14531, 14714, 14897, 15082, 15268, 15456, 15645, 15835, 16027, 16220, 16414, 16610, 16807,
    17005, 17205, 17406, 17609, 17812, 18018, 18224, 18432, 18642, 18852, 19064, 19278, 19493,
    19709, 19927, 20146, 20366, 20588, 20811, 21036, 21262, 21489, 21718, 21949, 22180, 22413,
    22648, 22884, 23121, 23360, 23601, 23842, 24085, 24330, 24576, 24824, 25072, 25323, 25575,
    25828, 26083, 26339, 26597, 26856, 27116, 27378, 27642, 27907, 28173, 28441, 28711, 28982,
    29254, 29528, 29804, 30080, 30359, 30639, 30920, 31203, 31487, 31773, 32061, 32350, 32640,
]);
static SRGB_LIMITED: LinearTable = LinearTable::new([
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 12, 23, 35, 46, 58, 69, 81, 92, 104, 116,
    129, 143, 158, 173, 190, 207, 225, 244, 264, 285, 307, 329, 353, 378, 403, 430, 458, 486, 516,
    547, 578, 611, 645, 680, 716, 753, 791, 831, 871, 912, 955, 999, 1044, 1090, 1137, 1186, 1235,
    1286, 1338, 1391, 1446, 1501, 1558, 1616, 1676, 1736, 1798, 1861, 1926, 1991, 2058, 2127, 2196,
    2267, 2339, 2413, 2488, 2564, 2641, 2720, 2800, 2882, 2965, 3049, 3135, 3222, 3311, 3401, 3492,
    3585, 3679, 3775, 3872, 3970, 4070, 4172, 4274, 4379, 4484, 4592, 4700, 4811, 4922, 5036, 5150,
    5267, 5384, 5504, 5624, 5747, 5871, 5996, 6123, 6251, 6382, 6513, 6646, 6781, 6918, 7055, 7195,
    7336, 7479, 7623, 7769, 7917, 8066, 8217, 8369, 8523, 8679, 8836, 8996, 9156, 9319, 9483, 9648,
    9816, 9985, 10155, 10328, 10502, 10678, 10855, 11035, 11216, 11398, 11583, 11769, 11957, 12146,
    12338, 12531, 12726, 12922, 13121, 13321, 13523, 13726, 13932, 14139, 14348, 14559, 14771,
    14986, 15202, 15420, 15640, 15861, 16085, 16310, 16537, 16766, 16997, 17230, 17464, 17701,
    17939, 18179, 18421, 18665, 18910, 19158, 19407, 19658, 19912, 20167, 20424, 20683, 20943,
    21206, 21471, 21737, 22006, 22276, 22548, 22822, 23099, 23377, 23657, 23939, 24223, 24508,
    24796, 25086, 25378, 25672, 25967, 26265, 26565, 26866, 27170, 27476, 27783, 28093, 28405,
    28718, 29034, 29352, 29671, 29993, 30317, 30643, 30970, 31300, 31632, 31966, 32302, 32640,
    32640, 32640, 32640, 32640, 32640, 32640, 32640, 32640, 32640, 32640, 32640, 32640, 32640,
    32640, 32640, 32640, 32640, 32640, 32640, 32640,
]);
static BT709_FULL: LinearTable = LinearTable::new([
    0, 28, 57, 85, 114, 142, 171, 199, 228, 256, 284, 313, 341, 370, 398, 427, 455, 484, 512, 540,
    569, 596, 625, 654, 685, 716, 748, 781, 815, 849, 884, 920, 957, 994, 1033, 1072, 1112, 1153,
    1194, 1237, 1280, 1324, 1368, 1414, 1461, 1508, 1556, 1605, 1655, 1705, 1757, 1809, 1862, 1916,
    1971, 2027, 2083, 2141, 2199, 2258, 2318, 2379, 2441, 2503, 2567, 2631, 2696, 2763, 2830, 2897,
    2966, 3036, 3106, 3178, 3250, 3323, 3398, 3473, 3548, 3625, 3703, 3782, 3861, 3942, 4023, 4105,
    4189, 4273, 4358, 4444, 4531, 4618, 4707, 4797, 4888, 4979, 5072, 5165, 5259, 5355, 5451, 5548,
    5646, 5745, 5845, 5946, 6048, 6151, 6255, 6360, 6465, 6572, 6680, 6789, 6898, 7009, 7120, 7233,
    7346, 7461, 7576, 7693, 7810, 7928, 8048, 8168, 8289, 8411, 8535, 8659, 8784, 8910, 9038, 9166,
    9295, 9425, 9557, 9689, 9822, 9956, 10091, 10228, 10365, 10503, 10642, 10783, 10924, 11066,
    11209, 11354, 11499, 11645, 11793, 11941, 12090, 12241, 12392, 12545, 12698, 12853, 13008,
    13165, 13322, 13481, 13641, 13801, 13963, 14126, 14290, 14454, 14620, 14787, 14955, 15124,
    15294, 15465, 15637, 15811, 15985, 16160, 16337, 16514, 16692, 16872, 17053, 17234, 17417,
    17601, 17785, 17971, 18158, 18346, 18535, 18725, 18917, 19109, 19302, 19497, 19692, 19889,
    20086, 20285, 20485, 20686, 20888, 21091, 21295, 21500, 21706, 21913, 22122, 22331, 22542,
    22754, 22966, 23180, 23395, 23611, 23829, 24047, 24266, 24487, 24708, 24931, 25154, 25379,
    25605, 25832, 26060, 26290, 26520, 26751, 26984, 27217, 27452, 27688, 27925, 28163, 28402,
    28643, 28884, 29127, 29370, 29615, 29861, 30108, 30356, 30605, 30856, 31107, 31360, 31614,
    31869, 32125, 32382, 32640,
]);
static BT709_LIMITED: LinearTable = LinearTable::new([
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 33, 66, 99, 132, 166, 199, 232, 265, 298,
    331, 364, 397, 431, 464, 497, 530, 563, 594, 628, 663, 699, 736, 774, 813, 853, 894, 936, 979,
    1024, 1069, 1116, 1163, 1212, 1262, 1313, 1365, 1418, 1472, 1528, 1584, 1642, 1700, 1760, 1821,
    1884, 1947, 2011, 2077, 2144, 2212, 2281, 2351, 2423, 2496, 2570, 2645, 2721, 2798, 2877, 2957,
    3038, 3120, 3204, 3288, 3374, 3461, 3550, 3639, 3730, 3822, 3915, 4010, 4105, 4202, 4301, 4400,
    4501, 4603, 4706, 4810, 4916, 5023, 5132, 5241, 5352, 5464, 5578, 5692, 5808, 5925, 6044, 6164,
    6285, 6407, 6531, 6656, 6783, 6910, 7039, 7169, 7301, 7434, 7568, 7704, 7841, 7979, 8118, 8259,
    8401, 8545, 8690, 8836, 8984, 9132, 9283, 9434, 9587, 9742, 9897, 10054, 10213, 10372, 10533,
    10696, 10860, 11025, 11192, 11360, 11529, 11700, 11872, 12045, 12220, 12396, 12574, 12753,
    12933, 13115, 13298, 13483, 13669, 13856, 14045, 14236, 14427, 14620, 14815, 15011, 15208,
    15407, 15607, 15808, 16011, 16216, 16421, 16629, 16837, 17048, 17259, 17472, 17687, 17902,
    18120, 18338, 18559, 18780, 19003, 19228, 19454, 19681, 19910, 20141, 20372, 20606, 20840,
    21077, 21314, 21553, 21794, 22036, 22280, 22525, 22771, 23019, 23269, 23519, 23772, 24026,
    24281, 24538, 24796, 25056, 25318, 25580, 25845, 26110, 26378, 26647, 26917, 27189, 27462,
    27737, 28013, 28291, 28570, 28851, 29133, 29417, 29703, 29990, 30278, 30568, 30859, 31152,
    31447, 31743, 32040, 32339, 32640, 32640, 32640, 32640, 32640, 32640, 32640, 32640, 32640,
    32640, 32640, 32640, 32640, 32640, 32640, 32640, 32640, 32640, 32640, 32640, 32640,
]);

#[cfg(test)]
mod tests {
    use super::*;

    fn srgb(v: f64) -> f64 {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }

    fn bt709(v: f64) -> f64 {
        if v < 0.081 {
            v / 4.5
        } else {
            ((v + 0.099) / 1.099).powf(1.0 / 0.45)
        }
    }

    #[test]
    fn built_in_tables_are_their_curves() {
        let full = |c: usize| c as f64 / 255.0;
        let limited = |c: usize| ((c as f64 - 16.0) / 219.0).clamp(0.0, 1.0);
        type Curve = fn(f64) -> f64;
        let cases: [(&LinearTable, Curve, bool); 4] = [
            (&SRGB_FULL, srgb, false),
            (&SRGB_LIMITED, srgb, true),
            (&BT709_FULL, bt709, false),
            (&BT709_LIMITED, bt709, true),
        ];
        for (table, curve, is_limited) in cases {
            for (code, &got) in table.lights().iter().enumerate() {
                let v = if is_limited {
                    limited(code)
                } else {
                    full(code)
                };
                let want = (curve(v) * f64::from(LINEAR_ONE)).round();
                assert_eq!(f64::from(got), want, "code {code}");
            }
        }
    }

    #[test]
    fn tables_follow_the_frame_or_the_caller() {
        use eidos_core::{FourCc, Resolution};
        let res = Resolution::new(4, 4).expect("res");
        let format = |color, range| MediaFormat::new(FourCc::GREY, res, color, range);
        let full = format(ColorSpace::Srgb, ColorRange::Full);
        let unknown = format(ColorSpace::Unknown, ColorRange::Unknown);
        assert_eq!(InputTransfer::FromFrame.table(full), Some(&SRGB_FULL));
        assert_eq!(
            InputTransfer::FromFrame.table(format(ColorSpace::Srgb, ColorRange::Limited)),
            Some(&SRGB_LIMITED)
        );
        for color in [ColorSpace::Bt709, ColorSpace::Bt2020, ColorSpace::Bt601] {
            assert_eq!(
                InputTransfer::FromFrame.table(format(color, ColorRange::Full)),
                Some(&BT709_FULL)
            );
        }
        assert_eq!(InputTransfer::FromFrame.table(unknown), None);
        assert_eq!(InputTransfer::Linear.table(full), None);
        assert_eq!(InputTransfer::Srgb.table(unknown), Some(&SRGB_FULL));
        assert_eq!(InputTransfer::Bt709.table(unknown), Some(&BT709_FULL));
        let ramp: [f32; 256] = core::array::from_fn(|c| c as f32 * 0.5);
        let table: &'static LinearizationTable =
            Box::leak(Box::new(LinearizationTable::new(&ramp).expect("table")));
        let transfer = InputTransfer::Table(table);
        let got = transfer.table(unknown).expect("table");
        assert_eq!(got.lights()[255], LINEAR_ONE);
        assert_eq!(got.lights()[0], 0);
        assert_eq!(
            got.lights()[128],
            (128.0 * f64::from(LINEAR_ONE) / 255.0).round() as u16
        );
    }

    #[test]
    fn encoding_knots_invert_to_the_code_table() {
        // A straight curve is the identity.
        let table =
            LinearizationTable::from_encode_knots(&[(0.0, 0.0), (1.0, 1.0)]).expect("knots");
        for (code, &v) in table.codes.lights().iter().enumerate() {
            assert_eq!(f64::from(v), (code as f64 * 128.0).round(), "code {code}");
        }
        // The sRGB encoding as 4097 knots inverts to the sRGB table within
        // the knots' own spacing.
        let encode = |l: f64| {
            if l <= 0.003_130_8 {
                12.92 * l
            } else {
                1.055 * l.powf(1.0 / 2.4) - 0.055
            }
        };
        let knots: Vec<(f32, f32)> = (0..=4096)
            .map(|k| {
                let l = f64::from(k) / 4096.0;
                (l as f32, encode(l) as f32)
            })
            .collect();
        let table = LinearizationTable::from_encode_knots(&knots).expect("knots");
        for (code, (&got, &want)) in table
            .codes
            .lights()
            .iter()
            .zip(SRGB_FULL.lights())
            .enumerate()
        {
            assert!(got.abs_diff(want) <= 4, "code {code}: {got} vs {want}");
        }
        // A flat stretch of codes takes its least light; codes past the
        // knots clamp.
        let table = LinearizationTable::from_encode_knots(&[
            (0.2, 0.1),
            (0.5, 0.5),
            (0.6, 0.5),
            (0.9, 0.8),
        ])
        .expect("knots");
        let light = table.light();
        assert_eq!(light[0], light[25]);
        assert!((light[255] - 1.0).abs() < 1e-6);
        assert!((f64::from(light[0]) - 0.2 / 0.9).abs() < 1e-4);
        assert_eq!(
            LinearizationTable::from_encode_knots(&[(0.0, 0.0), (0.5, 0.6), (0.4, 0.7)]),
            Err(LinearizationTableError::KnotNotIncreasing { knot: 2 })
        );
        assert_eq!(
            LinearizationTable::from_encode_knots(&[(0.0, 0.0), (0.5, 0.6), (0.7, 0.5)]),
            Err(LinearizationTableError::KnotNotIncreasing { knot: 2 })
        );
        assert_eq!(
            LinearizationTable::from_encode_knots(&[(0.0, 0.0)]),
            Err(LinearizationTableError::FewKnots)
        );
        assert_eq!(
            LinearizationTable::from_encode_knots(&[(0.0, 0.0), (1.5, 1.0)]),
            Err(LinearizationTableError::KnotOutOfRange { knot: 1 })
        );
    }

    #[test]
    fn caller_tables_are_checked_once() {
        let ramp: [f32; 256] = core::array::from_fn(|c| c as f32);
        assert!(LinearizationTable::new(&ramp).is_ok());
        let mut bad = ramp;
        bad[100] = 98.0;
        assert_eq!(
            LinearizationTable::new(&bad),
            Err(LinearizationTableError::Decreasing { code: 100 })
        );
        let mut bad = ramp;
        bad[7] = f32::NAN;
        assert_eq!(
            LinearizationTable::new(&bad),
            Err(LinearizationTableError::NotFinite { code: 7 })
        );
        let mut bad = [0.0f32; 256];
        assert_eq!(
            LinearizationTable::new(&bad),
            Err(LinearizationTableError::Dark)
        );
        bad[0] = -1.0;
        assert_eq!(
            LinearizationTable::new(&bad),
            Err(LinearizationTableError::Negative { code: 0 })
        );
        let text = LinearizationTableError::Decreasing { code: 100 }.to_string();
        assert!(
            text.contains("code 100") && text.contains("must not decrease"),
            "{text}"
        );
    }
}
