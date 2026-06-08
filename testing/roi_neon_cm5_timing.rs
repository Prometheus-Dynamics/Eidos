use std::cmp::{max, min};
use std::env;
use std::fs;
use std::time::Instant;

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn sched_setaffinity(pid: i32, cpusetsize: usize, mask: *const u64) -> i32;
    fn mlockall(flags: i32) -> i32;
}

const WIDTH: usize = 1280;
const HEIGHT: usize = 720;
const PIXELS: usize = WIDTH * HEIGHT;
const TILE: usize = 32;
const TREE_TILE: usize = 8;
const TREE_COLS: usize = WIDTH / TREE_TILE;
const TREE_ROWS: usize = HEIGHT / TREE_TILE;
const TREE_TILES: usize = TREE_COLS * TREE_ROWS;

#[derive(Clone)]
struct Frame {
    gray: Vec<u8>,
    tag_labels: Vec<u16>,
    tag_pixels: Vec<usize>,
    expected_box_mask: Vec<u8>,
    expected_box_pixels: usize,
}

#[derive(Clone, Copy, Debug)]
struct BoxI {
    x0: u16,
    y0: u16,
    x1: u16,
    y1: u16,
}

impl BoxI {
    #[inline(always)]
    fn width(self) -> usize {
        usize::from(self.x1.saturating_sub(self.x0))
    }

    #[inline(always)]
    fn height(self) -> usize {
        usize::from(self.y1.saturating_sub(self.y0))
    }

    #[inline(always)]
    fn area(self) -> usize {
        self.width().saturating_mul(self.height())
    }
}

#[derive(Clone, Copy)]
enum Post {
    None,
    Dilate(usize),
    Close(usize),
}

#[derive(Clone, Copy)]
struct PixelCcConfig {
    post: Post,
    pad: usize,
    min_area: usize,
    min_side: usize,
    max_box_area: usize,
    merge_gap: usize,
}

#[derive(Clone, Copy)]
struct TileConfig {
    min_pixels: u16,
    dilate_radius: usize,
    pad: usize,
    min_tiles: usize,
    merge_gap: usize,
}

#[derive(Clone, Copy)]
enum RoiVariant {
    Pixel {
        name: &'static str,
        config: PixelCcConfig,
    },
    Tile {
        name: &'static str,
        config: TileConfig,
    },
    TileTree {
        name: &'static str,
    },
    Hybrid {
        name: &'static str,
        base: PixelCcConfig,
        supplement: PixelCcConfig,
        limited_merge_gap: usize,
        limited_merge_max_area: usize,
    },
}

impl RoiVariant {
    fn name(self) -> &'static str {
        match self {
            Self::Pixel { name, .. }
            | Self::Tile { name, .. }
            | Self::TileTree { name }
            | Self::Hybrid { name, .. } => name,
        }
    }
}

#[derive(Default, Clone, Copy)]
struct StageUs {
    mask: f64,
    base_post: f64,
    base_ccl: f64,
    supplement_post: f64,
    supplement_ccl: f64,
    merge: f64,
    total: f64,
}

#[derive(Default)]
struct Score {
    oracle_pixels: usize,
    expected_box_pixels: usize,
    roi_pixels: usize,
    true_positive_pixels: usize,
    false_positive_pixels: usize,
    expected_box_hit_pixels: usize,
    outside_expected_box_pixels: usize,
    tags_total: usize,
    tags_covered50: usize,
    tags_covered90: usize,
    tags_covered99: usize,
    min_tag_cover_x1000: usize,
    fp_density_sum: f64,
    area_ratio_sum: f64,
    outside_expected_box_ratio_sum: f64,
    strict_score_sum: f64,
    roi_count_sum: usize,
    max_roi_count: usize,
    frames: usize,
}

#[derive(Default)]
struct Scratch {
    tile_means: Vec<u32>,
    tile_backgrounds: Vec<u32>,
    tile_ranges: Vec<u8>,
    tile_active_counts: Vec<u16>,
    tile_active: Vec<u8>,
    tile_tmp: Vec<u8>,
    tile_visited: Vec<u8>,
    tile_stack: Vec<usize>,
    tree_count: Vec<u16>,
    tree_mean: Vec<f32>,
    tree_range: Vec<f32>,
    tree_n3: Vec<f32>,
    tree_n5: Vec<f32>,
    tree_active: Vec<u8>,
    tree_seed: Vec<u8>,
    tree_tmp: Vec<u8>,
    mask: Vec<u8>,
    post_a: Vec<u8>,
    post_b: Vec<u8>,
    post_c: Vec<u8>,
    roi_mask: Vec<u8>,
    morph_deque: Vec<usize>,
    previous_runs: Vec<CclRun>,
    current_runs: Vec<CclRun>,
    recorded_runs: Vec<RecordedRun>,
    parent: Vec<usize>,
    tag_hits: Vec<usize>,
    total_samples: Vec<f64>,
    mask_samples: Vec<f64>,
    roi_samples: Vec<f64>,
    base_post_samples: Vec<f64>,
    base_ccl_samples: Vec<f64>,
    supplement_post_samples: Vec<f64>,
    supplement_ccl_samples: Vec<f64>,
    merge_samples: Vec<f64>,
}

#[derive(Clone, Copy)]
struct CclRun {
    x0: u16,
    x1: u16,
    label: usize,
}

#[derive(Clone, Copy)]
struct RecordedRun {
    y: u16,
    x0: u16,
    x1: u16,
    label: usize,
}

#[derive(Clone, Copy)]
struct ComponentAcc {
    area: usize,
    min_x: u16,
    min_y: u16,
    max_x: u16,
    max_y: u16,
    used: bool,
}

#[allow(dead_code)]
const TREE_FEATURE: [i16; 117] = [
    7, 7, 2, 7, 2, -2, -2, -2, 7, 12, 3, -2, -2, 11, -2, -2,
    2, 2, -2, -2, 12, -2, -2, 2, 1, 2, 6, -2, -2, 6, -2, -2,
    2, 12, -2, -2, 3, -2, -2, 1, 12, 3, -2, -2, 2, -2, -2, 6,
    8, -2, -2, 7, -2, -2, 7, 0, 2, 3, 2, -2, -2, 2, -2, -2,
    6, 2, -2, -2, 3, -2, -2, 2, 12, 3, -2, -2, 11, -2, -2, 1,
    12, -2, -2, 3, -2, -2, 11, 2, 2, 1, -2, -2, 12, -2, -2, 6,
    11, -2, -2, 3, -2, -2, 2, 2, 12, -2, -2, 0, -2, -2, 12, 11,
    -2, -2, 1, -2, -2,
];
#[allow(dead_code)]
const TREE_THRESHOLD: [f32; 117] = [
    6.5, 1.5, 3.92969, 0.5, 1.0, -2.0, -2.0, -2.0,
    0.5, 65.5, 3.01305, -2.0, -2.0, 0.5, -2.0, -2.0,
    20.0391, 10.0234, -2.0, -2.0, 137.5, -2.0, -2.0, 17.9922,
    1.5, 3.0, 0.5, -2.0, -2.0, 0.5, -2.0, -2.0,
    15.9922, 3.0, -2.0, -2.0, 2.14547, -2.0, -2.0, 63.5,
    153.5, 4.99755, -2.0, -2.0, 214.023, -2.0, -2.0, 0.5,
    957.0, -2.0, -2.0, 5.5, -2.0, -2.0, 10.5, 2.5,
    27.9922, 2.4236, 3.1875, -2.0, -2.0, 17.9922, -2.0, -2.0,
    0.5, 210.008, -2.0, -2.0, 5.23953, -2.0, -2.0, 23.9922,
    9.5, 2.24295, -2.0, -2.0, 7.5, -2.0, -2.0, 20.5,
    136.5, -2.0, -2.0, 16.6241, -2.0, -2.0, 29.5, 56.0078,
    17.9922, 8.5, -2.0, -2.0, 35.5, -2.0, -2.0, 8.5,
    7.5, -2.0, -2.0, 2.60923, -2.0, -2.0, 162.008, 121.977,
    184.5, -2.0, -2.0, 45.5, -2.0, -2.0, 264.5, 51.5,
    -2.0, -2.0, 158.5, -2.0, -2.0,
];
#[allow(dead_code)]
const TREE_LEFT: [i16; 117] = [
    1, 2, 3, 4, 5, -1, -1, -1, 9, 10, 11, -1, -1, 14, -1, -1,
    17, 18, -1, -1, 21, -1, -1, 24, 25, 26, 27, -1, -1, 30, -1, -1,
    33, 34, -1, -1, 37, -1, -1, 40, 41, 42, -1, -1, 45, -1, -1, 48,
    49, -1, -1, 52, -1, -1, 55, 56, 57, 58, 59, -1, -1, 62, -1, -1,
    65, 66, -1, -1, 69, -1, -1, 72, 73, 74, -1, -1, 77, -1, -1, 80,
    81, -1, -1, 84, -1, -1, 87, 88, 89, 90, -1, -1, 93, -1, -1, 96,
    97, -1, -1, 100, -1, -1, 103, 104, 105, -1, -1, 108, -1, -1, 111, 112,
    -1, -1, 115, -1, -1,
];
#[allow(dead_code)]
const TREE_RIGHT: [i16; 117] = [
    54, 23, 8, 7, 6, -1, -1, -1, 16, 13, 12, -1, -1, 15, -1, -1,
    20, 19, -1, -1, 22, -1, -1, 39, 32, 29, 28, -1, -1, 31, -1, -1,
    36, 35, -1, -1, 38, -1, -1, 47, 44, 43, -1, -1, 46, -1, -1, 51,
    50, -1, -1, 53, -1, -1, 86, 71, 64, 61, 60, -1, -1, 63, -1, -1,
    68, 67, -1, -1, 70, -1, -1, 79, 76, 75, -1, -1, 78, -1, -1, 83,
    82, -1, -1, 85, -1, -1, 102, 95, 92, 91, -1, -1, 94, -1, -1, 99,
    98, -1, -1, 101, -1, -1, 110, 107, 106, -1, -1, 109, -1, -1, 114, 113,
    -1, -1, 116, -1, -1,
];
#[allow(dead_code)]
const TREE_PROB_POS: [f32; 117] = [
    0.60219, 0.115795, 0.0345979, 0.296835, 0.258856, 0.0, 0.27045, 0.911765,
    0.0258581, 0.0191767, 0.0156774, 0.0132118, 0.0936792, 0.136914, 0.175617, 0.0315956,
    0.115533, 0.427673, 0.704023, 0.350242, 0.0685839, 0.0507079, 0.359477, 0.277454,
    0.749604, 0.605485, 0.934638, 0.916061, 0.954428, 0.267322, 0.170316, 0.497118,
    0.852701, 0.89165, 0.90266, 0.552326, 0.667823, 0.404412, 0.812081, 0.210086,
    0.179703, 0.154259, 0.130646, 0.354605, 0.311596, 0.359705, 0.0953678, 0.679752,
    0.0283286, 0.0, 0.147059, 0.731001, 0.587422, 0.799342, 0.826969, 0.622224,
    0.442572, 0.677347, 0.573365, 0.934735, 0.512486, 0.84042, 0.911645, 0.772059,
    0.391095, 0.673768, 0.701308, 0.286299, 0.338309, 0.254071, 0.533642, 0.797223,
    0.911008, 0.935817, 0.891101, 0.955777, 0.506799, 0.0326797, 0.617378, 0.761552,
    0.355042, 0.140526, 0.79321, 0.812026, 0.691152, 0.847389, 0.877015, 0.819549,
    0.86257, 0.923313, 0.903869, 0.961406, 0.809227, 0.74872, 0.858544, 0.656835,
    0.508349, 0.355472, 0.712403, 0.803174, 0.857667, 0.664452, 0.90695, 0.915276,
    0.921934, 0.90578, 0.936454, 0.87906, 0.903312, 0.719069, 0.779357, 0.651438,
    0.41866, 0.68579, 0.845536, 0.822424, 0.977564,
];

const CHEAP_TREE_FEATURE: [i16; 61] = [
    4, 4, 2, 4, 2, -2, -2, -2, 4, 1, -2, -2, 2, -2, -2, 2,
    1, 2, -2, -2, 2, -2, -2, 1, 2, -2, -2, 3, -2, -2, 4, 0,
    2, 1, -2, -2, 3, -2, -2, 2, 0, -2, -2, 1, -2, -2, 2, 1,
    2, -2, -2, 0, -2, -2, 0, 4, -2, -2, 1, -2, -2,
];
const CHEAP_TREE_THRESHOLD: [f32; 61] = [
    6.5, 1.5, 3.92969, 0.5, 1.0, -2.0, -2.0, -2.0,
    0.5, 11.5, -2.0, -2.0, 20.0391, -2.0, -2.0, 17.9922,
    1.5, 3.0, -2.0, -2.0, 15.9922, -2.0, -2.0, 63.5,
    21.9922, -2.0, -2.0, 0.5, -2.0, -2.0, 10.5, 2.5,
    27.9922, 7.5, -2.0, -2.0, 0.5, -2.0, -2.0, 23.9922,
    63.5, -2.0, -2.0, 20.5, -2.0, -2.0, 144.07, 74.5,
    74.0078, -2.0, -2.0, 7.5, -2.0, -2.0, 38.5, 15.5,
    -2.0, -2.0, 74.5, -2.0, -2.0,
];
const CHEAP_TREE_LEFT: [i16; 61] = [
    1, 2, 3, 4, 5, -1, -1, -1, 9, 10, -1, -1, 13, -1, -1, 16,
    17, 18, -1, -1, 21, -1, -1, 24, 25, -1, -1, 28, -1, -1, 31, 32,
    33, 34, -1, -1, 37, -1, -1, 40, 41, -1, -1, 44, -1, -1, 47, 48,
    49, -1, -1, 52, -1, -1, 55, 56, -1, -1, 59, -1, -1,
];
const CHEAP_TREE_RIGHT: [i16; 61] = [
    30, 15, 8, 7, 6, -1, -1, -1, 12, 11, -1, -1, 14, -1, -1, 23,
    20, 19, -1, -1, 22, -1, -1, 27, 26, -1, -1, 29, -1, -1, 46, 39,
    36, 35, -1, -1, 38, -1, -1, 43, 42, -1, -1, 45, -1, -1, 54, 51,
    50, -1, -1, 53, -1, -1, 58, 57, -1, -1, 60, -1, -1,
];
const CHEAP_TREE_PROB_POS: [f32; 61] = [
    0.60219, 0.115795, 0.0345979, 0.296835, 0.258856, 0.0, 0.27045, 0.911765,
    0.0258581, 0.0191767, 0.0172185, 0.0749097, 0.115533, 0.427673, 0.0685839, 0.277454,
    0.749604, 0.605485, 0.934638, 0.267322, 0.852701, 0.89165, 0.667823, 0.210086,
    0.179703, 0.428139, 0.167027, 0.679752, 0.0283286, 0.731001, 0.826969, 0.622224,
    0.442572, 0.677347, 0.568852, 0.807453, 0.391095, 0.673768, 0.338309, 0.797223,
    0.911008, 0.938935, 0.834887, 0.761552, 0.355042, 0.812026, 0.877015, 0.884739,
    0.870173, 0.883689, 0.820054, 0.931158, 0.813953, 0.933111, 0.777216, 0.810815,
    0.776898, 0.886564, 0.58691, 0.447861, 0.783989,
];

fn variants_from_args(names: &[String]) -> Result<Vec<RoiVariant>, Box<dyn std::error::Error>> {
    let all = vec![
        RoiVariant::Pixel {
            name: "pixel_cc_dilate8_pad0_area128",
            config: PixelCcConfig {
                post: Post::Dilate(8),
                pad: 0,
                min_area: 128,
                min_side: 8,
                max_box_area: 0,
                merge_gap: 0,
            },
        },
        RoiVariant::Pixel {
            name: "pixel_cc_close7_pad4_area64",
            config: PixelCcConfig {
                post: Post::Close(3),
                pad: 4,
                min_area: 64,
                min_side: 5,
                max_box_area: 0,
                merge_gap: 0,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad6_area4_gap0",
            config: PixelCcConfig {
                post: Post::None,
                pad: 6,
                min_area: 4,
                min_side: 1,
                max_box_area: 0,
                merge_gap: 0,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad8_area8_gap0",
            config: PixelCcConfig {
                post: Post::None,
                pad: 8,
                min_area: 8,
                min_side: 1,
                max_box_area: 0,
                merge_gap: 0,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad10_area8_gap0",
            config: PixelCcConfig {
                post: Post::None,
                pad: 10,
                min_area: 8,
                min_side: 1,
                max_box_area: 0,
                merge_gap: 0,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad12_area8_gap0",
            config: PixelCcConfig {
                post: Post::None,
                pad: 12,
                min_area: 8,
                min_side: 1,
                max_box_area: 0,
                merge_gap: 0,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad14_area8_gap0",
            config: PixelCcConfig {
                post: Post::None,
                pad: 14,
                min_area: 8,
                min_side: 1,
                max_box_area: 0,
                merge_gap: 0,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad8_area8_gap4",
            config: PixelCcConfig {
                post: Post::None,
                pad: 8,
                min_area: 8,
                min_side: 1,
                max_box_area: 0,
                merge_gap: 4,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad8_area8_gap4_lim30k",
            config: PixelCcConfig {
                post: Post::None,
                pad: 8,
                min_area: 8,
                min_side: 1,
                max_box_area: 30_000,
                merge_gap: 4,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad8_area8_gap4_lim50k",
            config: PixelCcConfig {
                post: Post::None,
                pad: 8,
                min_area: 8,
                min_side: 1,
                max_box_area: 50_000,
                merge_gap: 4,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad8_area8_gap4_lim100k",
            config: PixelCcConfig {
                post: Post::None,
                pad: 8,
                min_area: 8,
                min_side: 1,
                max_box_area: 100_000,
                merge_gap: 4,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad8_area8_gap8",
            config: PixelCcConfig {
                post: Post::None,
                pad: 8,
                min_area: 8,
                min_side: 1,
                max_box_area: 0,
                merge_gap: 8,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad8_area8_gap16",
            config: PixelCcConfig {
                post: Post::None,
                pad: 8,
                min_area: 8,
                min_side: 1,
                max_box_area: 0,
                merge_gap: 16,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad10_area16_gap8",
            config: PixelCcConfig {
                post: Post::None,
                pad: 10,
                min_area: 16,
                min_side: 1,
                max_box_area: 0,
                merge_gap: 8,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad12_area16_gap0",
            config: PixelCcConfig {
                post: Post::None,
                pad: 12,
                min_area: 16,
                min_side: 1,
                max_box_area: 0,
                merge_gap: 0,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad16_area16_gap0",
            config: PixelCcConfig {
                post: Post::None,
                pad: 16,
                min_area: 16,
                min_side: 1,
                max_box_area: 0,
                merge_gap: 0,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad12_area16_gap24",
            config: PixelCcConfig {
                post: Post::None,
                pad: 12,
                min_area: 16,
                min_side: 1,
                max_box_area: 0,
                merge_gap: 24,
            },
        },
        RoiVariant::Pixel {
            name: "raw_cc_pad16_area32_gap32",
            config: PixelCcConfig {
                post: Post::None,
                pad: 16,
                min_area: 32,
                min_side: 2,
                max_box_area: 0,
                merge_gap: 32,
            },
        },
        RoiVariant::Tile {
            name: "tile_active_min8_d0_pad0_gap0",
            config: TileConfig {
                min_pixels: 8,
                dilate_radius: 0,
                pad: 0,
                min_tiles: 1,
                merge_gap: 0,
            },
        },
        RoiVariant::Tile {
            name: "tile_active_min16_d0_pad0_gap0",
            config: TileConfig {
                min_pixels: 16,
                dilate_radius: 0,
                pad: 0,
                min_tiles: 1,
                merge_gap: 0,
            },
        },
        RoiVariant::Tile {
            name: "tile_active_min32_d0_pad0_gap0",
            config: TileConfig {
                min_pixels: 32,
                dilate_radius: 0,
                pad: 0,
                min_tiles: 1,
                merge_gap: 0,
            },
        },
        RoiVariant::Tile {
            name: "tile_active_min64_d0_pad0_gap0",
            config: TileConfig {
                min_pixels: 64,
                dilate_radius: 0,
                pad: 0,
                min_tiles: 1,
                merge_gap: 0,
            },
        },
        RoiVariant::Tile {
            name: "tile_active_min8_d1_pad0_gap0",
            config: TileConfig {
                min_pixels: 8,
                dilate_radius: 1,
                pad: 0,
                min_tiles: 1,
                merge_gap: 0,
            },
        },
        RoiVariant::Tile {
            name: "tile_active_min16_d1_pad0_gap0",
            config: TileConfig {
                min_pixels: 16,
                dilate_radius: 1,
                pad: 0,
                min_tiles: 1,
                merge_gap: 0,
            },
        },
        RoiVariant::Tile {
            name: "tile_active_min32_d1_pad0_gap0",
            config: TileConfig {
                min_pixels: 32,
                dilate_radius: 1,
                pad: 0,
                min_tiles: 1,
                merge_gap: 0,
            },
        },
        RoiVariant::Tile {
            name: "tile_active_min64_d1_pad0_gap0",
            config: TileConfig {
                min_pixels: 64,
                dilate_radius: 1,
                pad: 0,
                min_tiles: 1,
                merge_gap: 0,
            },
        },
        RoiVariant::TileTree {
            name: "oracle_tree6_thr03_d1_runs8",
        },
        RoiVariant::TileTree {
            name: "cheap_tree5_thr04_d1_runs8",
        },
        RoiVariant::Hybrid {
            name: "hybrid_close7_d8le30k_lmgap2_lim30k",
            base: PixelCcConfig {
                post: Post::Close(3),
                pad: 4,
                min_area: 64,
                min_side: 5,
                max_box_area: 0,
                merge_gap: 0,
            },
            supplement: PixelCcConfig {
                post: Post::Dilate(8),
                pad: 0,
                min_area: 128,
                min_side: 8,
                max_box_area: 30_000,
                merge_gap: 0,
            },
            limited_merge_gap: 2,
            limited_merge_max_area: 30_000,
        },
        RoiVariant::Hybrid {
            name: "hybrid_close7_d8le30k_lmgap8_lim50k",
            base: PixelCcConfig {
                post: Post::Close(3),
                pad: 4,
                min_area: 64,
                min_side: 5,
                max_box_area: 0,
                merge_gap: 0,
            },
            supplement: PixelCcConfig {
                post: Post::Dilate(8),
                pad: 0,
                min_area: 128,
                min_side: 8,
                max_box_area: 30_000,
                merge_gap: 0,
            },
            limited_merge_gap: 8,
            limited_merge_max_area: 50_000,
        },
        RoiVariant::Hybrid {
            name: "hybrid_close7_d8le30k_lmgap12_lim50k",
            base: PixelCcConfig {
                post: Post::Close(3),
                pad: 4,
                min_area: 64,
                min_side: 5,
                max_box_area: 0,
                merge_gap: 0,
            },
            supplement: PixelCcConfig {
                post: Post::Dilate(8),
                pad: 0,
                min_area: 128,
                min_side: 8,
                max_box_area: 30_000,
                merge_gap: 0,
            },
            limited_merge_gap: 12,
            limited_merge_max_area: 50_000,
        },
    ];
    if names.is_empty() {
        return Ok(all);
    }
    let mut out = Vec::new();
    for name in names {
        let Some(variant) = all.iter().copied().find(|variant| variant.name() == name) else {
            return Err(format!("unknown variant {name}").into());
        };
        out.push(variant);
    }
    Ok(out)
}

fn cap_g5_labels() -> Vec<String> {
    let mut labels = Vec::new();
    for i in 1..=22 {
        labels.push(format!("cap{i:03}"));
    }
    for i in 1..=9 {
        labels.push(format!("g5-cap{i:03}"));
    }
    labels
}

fn pin_to_cpu(cpu: usize) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    unsafe {
        if cpu >= u64::BITS as usize {
            return Err(format!("cpu index {cpu} too large").into());
        }
        let mask = 1u64 << cpu;
        let rc = sched_setaffinity(0, std::mem::size_of_val(&mask), &mask);
        if rc != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = cpu;
        Err("cpu affinity is linux-only".into())
    }
}

fn lock_memory_pages() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    unsafe {
        const MCL_CURRENT: i32 = 1;
        const MCL_FUTURE: i32 = 2;
        let rc = mlockall(MCL_CURRENT | MCL_FUTURE);
        if rc != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        Err("mlockall is linux-only".into())
    }
}

fn percentile(mut values: Vec<f64>, p: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let index = ((values.len() - 1) as f64 * p + 0.5).floor() as usize;
    values[index.min(values.len() - 1)]
}

fn print_timing(variant: &str, stage: &str, values: &[f64]) {
    let avg = if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    };
    let max_v = values.iter().copied().fold(0.0, f64::max);
    println!(
        "{variant},{stage},{},{avg:.3},{:.3},{:.3},{:.3},{:.3},{max_v:.3}",
        values.len(),
        percentile(values.to_vec(), 0.50),
        percentile(values.to_vec(), 0.90),
        percentile(values.to_vec(), 0.95),
        percentile(values.to_vec(), 0.99),
    );
}

#[cfg(target_arch = "aarch64")]
unsafe fn neon_tile_stats_u8(src: &[u8], x0: usize, x1: usize, y0: usize, y1: usize) -> (u32, u8, u8) {
    use std::arch::aarch64::*;

    let mut sum = 0u32;
    let mut min_value = u8::MAX;
    let mut max_value = 0u8;
    let mut x = x0;
    while x + 16 <= x1 {
        let mut sum_acc = vdupq_n_u16(0);
        let mut min_acc = vdupq_n_u8(u8::MAX);
        let mut max_acc = vdupq_n_u8(0);
        for y in y0..y1 {
            let v = vld1q_u8(src.as_ptr().add(y * WIDTH + x));
            sum_acc = vpadalq_u8(sum_acc, v);
            min_acc = vminq_u8(min_acc, v);
            max_acc = vmaxq_u8(max_acc, v);
        }
        sum = sum.saturating_add(vaddlvq_u16(sum_acc) as u32);
        min_value = min_value.min(vminvq_u8(min_acc));
        max_value = max_value.max(vmaxvq_u8(max_acc));
        x += 16;
    }
    while x + 8 <= x1 {
        let mut sum_acc = vdup_n_u16(0);
        let mut min_acc = vdup_n_u8(u8::MAX);
        let mut max_acc = vdup_n_u8(0);
        for y in y0..y1 {
            let v = vld1_u8(src.as_ptr().add(y * WIDTH + x));
            sum_acc = vpadal_u8(sum_acc, v);
            min_acc = vmin_u8(min_acc, v);
            max_acc = vmax_u8(max_acc, v);
        }
        sum = sum.saturating_add(vaddlv_u16(sum_acc) as u32);
        min_value = min_value.min(vminv_u8(min_acc));
        max_value = max_value.max(vmaxv_u8(max_acc));
        x += 8;
    }
    while x < x1 {
        for y in y0..y1 {
            let v = src[y * WIDTH + x];
            sum = sum.saturating_add(v as u32);
            min_value = min_value.min(v);
            max_value = max_value.max(v);
        }
        x += 1;
    }
    (sum, min_value, max_value)
}

#[cfg(target_arch = "aarch64")]
unsafe fn tile_mean_neon_mask(src: &[u8], scratch: &mut Scratch) {
    use std::arch::aarch64::*;

    const TILE: usize = 32;
    const RADIUS: usize = 1;
    const THRESHOLD: u8 = 8;
    const MIN_RANGE: u8 = 12;

    let tw = WIDTH.div_ceil(TILE);
    let th = HEIGHT.div_ceil(TILE);
    let tiles = tw * th;
    scratch.tile_means.resize(tiles, 0);
    scratch.tile_backgrounds.resize(tiles, 0);
    scratch.tile_ranges.resize(tiles, 0);
    scratch.tile_active_counts.resize(tiles, 0);
    scratch.mask.resize(PIXELS, 0);

    for ty in 0..th {
        let y0 = ty * TILE;
        let y1 = min(y0 + TILE, HEIGHT);
        for tx in 0..tw {
            let x0 = tx * TILE;
            let x1 = min(x0 + TILE, WIDTH);
            let (sum, tile_min, tile_max) = neon_tile_stats_u8(src, x0, x1, y0, y1);
            let n = (y1 - y0).saturating_mul(x1 - x0) as u32;
            let index = ty * tw + tx;
            scratch.tile_means[index] = (sum + n / 2) / n.max(1);
            scratch.tile_ranges[index] = tile_max.saturating_sub(tile_min);
        }
    }

    for ty in 0..th {
        let y0 = ty.saturating_sub(RADIUS);
        let y1 = min(ty + RADIUS, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(RADIUS);
            let x1 = min(tx + RADIUS, tw - 1);
            let mut sum = 0u32;
            let mut n = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    sum += scratch.tile_means[yy * tw + xx];
                    n += 1;
                }
            }
            scratch.tile_backgrounds[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    std::ptr::write_bytes(scratch.mask.as_mut_ptr(), 0, PIXELS);
    for ty in 0..th {
        let y0 = ty * TILE;
        let y1 = min(y0 + TILE, HEIGHT);
        for tx in 0..tw {
            let tile_index = ty * tw + tx;
            let bg = scratch.tile_backgrounds[tile_index];
            if scratch.tile_ranges[tile_index] < MIN_RANGE || bg < THRESHOLD as u32 {
                scratch.tile_active_counts[tile_index] = 0;
                continue;
            }
            let x0 = tx * TILE;
            let x1 = min(x0 + TILE, WIDTH);
            let cutoff = (bg - THRESHOLD as u32) as u8;
            let cutv = vdupq_n_u8(cutoff);
            let mut active_count = 0u32;
            for y in y0..y1 {
                let row = y * WIDTH;
                let mut x = x0;
                while x + 16 <= x1 {
                    let v = vld1q_u8(src.as_ptr().add(row + x));
                    let mask = vcleq_u8(v, cutv);
                    active_count += (vaddlvq_u8(mask) as u32) / 255;
                    vst1q_u8(scratch.mask.as_mut_ptr().add(row + x), mask);
                    x += 16;
                }
                while x < x1 {
                    if src[row + x] <= cutoff {
                        scratch.mask[row + x] = 255;
                        active_count += 1;
                    } else {
                        scratch.mask[row + x] = 0;
                    }
                    x += 1;
                }
            }
            scratch.tile_active_counts[tile_index] = active_count.min(u16::MAX as u32) as u16;
        }
    }
}

#[cfg(not(target_arch = "aarch64"))]
fn tile_mean_neon_mask(src: &[u8], scratch: &mut Scratch) {
    const TILE: usize = 32;
    const RADIUS: usize = 1;
    const THRESHOLD: u8 = 8;
    const MIN_RANGE: u8 = 12;

    let tw = WIDTH.div_ceil(TILE);
    let th = HEIGHT.div_ceil(TILE);
    let tiles = tw * th;
    scratch.tile_means.resize(tiles, 0);
    scratch.tile_backgrounds.resize(tiles, 0);
    scratch.tile_ranges.resize(tiles, 0);
    scratch.tile_active_counts.resize(tiles, 0);
    scratch.mask.resize(PIXELS, 0);
    for ty in 0..th {
        let y0 = ty * TILE;
        let y1 = min(y0 + TILE, HEIGHT);
        for tx in 0..tw {
            let x0 = tx * TILE;
            let x1 = min(x0 + TILE, WIDTH);
            let mut sum = 0u32;
            let mut mn = u8::MAX;
            let mut mx = 0u8;
            for y in y0..y1 {
                for x in x0..x1 {
                    let v = src[y * WIDTH + x];
                    sum += v as u32;
                    mn = mn.min(v);
                    mx = mx.max(v);
                }
            }
            let n = (y1 - y0).saturating_mul(x1 - x0) as u32;
            let index = ty * tw + tx;
            scratch.tile_means[index] = (sum + n / 2) / n.max(1);
            scratch.tile_ranges[index] = mx.saturating_sub(mn);
        }
    }
    for ty in 0..th {
        let y0 = ty.saturating_sub(RADIUS);
        let y1 = min(ty + RADIUS, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(RADIUS);
            let x1 = min(tx + RADIUS, tw - 1);
            let mut sum = 0u32;
            let mut n = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    sum += scratch.tile_means[yy * tw + xx];
                    n += 1;
                }
            }
            scratch.tile_backgrounds[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }
    scratch.mask.fill(0);
    for ty in 0..th {
        let y0 = ty * TILE;
        let y1 = min(y0 + TILE, HEIGHT);
        for tx in 0..tw {
            let idx = ty * tw + tx;
            let bg = scratch.tile_backgrounds[idx];
            if scratch.tile_ranges[idx] < MIN_RANGE || bg < THRESHOLD as u32 {
                scratch.tile_active_counts[idx] = 0;
                continue;
            }
            let cutoff = (bg - THRESHOLD as u32) as u8;
            let x0 = tx * TILE;
            let x1 = min(x0 + TILE, WIDTH);
            let mut active_count = 0u16;
            for y in y0..y1 {
                for x in x0..x1 {
                    if src[y * WIDTH + x] <= cutoff {
                        scratch.mask[y * WIDTH + x] = 255;
                        active_count = active_count.saturating_add(1);
                    } else {
                        scratch.mask[y * WIDTH + x] = 0;
                    }
                }
            }
            scratch.tile_active_counts[idx] = active_count;
        }
    }
}

fn run_tile_mean_mask(src: &[u8], scratch: &mut Scratch) {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        tile_mean_neon_mask(src, scratch);
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        tile_mean_neon_mask(src, scratch);
    }
}

fn filter_line(
    src: &[u8],
    n: usize,
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    radius: isize,
    want_max: bool,
    deque: &mut Vec<usize>,
) {
    deque.clear();
    let mut head = 0usize;
    for i in 0..(n as isize + radius + 1) {
        let add = min(max(i, 0) as usize, n.saturating_sub(1));
        let value = src[add * src_stride];
        while deque.len() > head {
            let back = *deque.last().unwrap();
            let back_value = src[back * src_stride];
            if (want_max && back_value >= value) || (!want_max && back_value <= value) {
                break;
            }
            deque.pop();
        }
        deque.push(add);
        let expired_before = i - 2 * radius;
        while deque.len() > head && (deque[head] as isize) < expired_before {
            head += 1;
        }
        let out = i - radius;
        if out >= 0 && out < n as isize {
            dst[out as usize * dst_stride] = src[deque[head] * src_stride];
        }
        if head > 256 && head * 2 > deque.len() {
            deque.drain(0..head);
            head = 0;
        }
    }
}

fn morph_radius(
    src: &[u8],
    tmp: &mut [u8],
    dst: &mut [u8],
    radius: usize,
    want_max: bool,
    deque: &mut Vec<usize>,
) {
    if radius == 0 {
        dst.copy_from_slice(src);
        return;
    }
    let r = radius as isize;
    for y in 0..HEIGHT {
        let row = y * WIDTH;
        filter_line(
            &src[row..row + WIDTH],
            WIDTH,
            1,
            &mut tmp[row..row + WIDTH],
            1,
            r,
            want_max,
            deque,
        );
    }
    for x in 0..WIDTH {
        filter_line(&tmp[x..], HEIGHT, WIDTH, &mut dst[x..], WIDTH, r, want_max, deque);
    }
}

fn postprocess_from_mask(post: Post, scratch: &mut Scratch) -> usize {
    scratch.post_a.resize(PIXELS, 0);
    scratch.post_b.resize(PIXELS, 0);
    scratch.post_c.resize(PIXELS, 0);
    match post {
        Post::None => {
            scratch.post_c.copy_from_slice(&scratch.mask);
        }
        Post::Dilate(radius) => {
            morph_radius(
                &scratch.mask,
                &mut scratch.post_a,
                &mut scratch.post_c,
                radius,
                true,
                &mut scratch.morph_deque,
            );
        }
        Post::Close(radius) => {
            morph_radius(
                &scratch.mask,
                &mut scratch.post_a,
                &mut scratch.post_b,
                radius,
                true,
                &mut scratch.morph_deque,
            );
            morph_radius(
                &scratch.post_b,
                &mut scratch.post_a,
                &mut scratch.post_c,
                radius,
                false,
                &mut scratch.morph_deque,
            );
        }
    }
    scratch.post_c.iter().step_by(4096).map(|v| usize::from(*v)).sum()
}

fn uf_find(parent: &mut [usize], mut index: usize) -> usize {
    while parent[index] != index {
        let grand = parent[parent[index]];
        parent[index] = grand;
        index = grand;
    }
    index
}

fn uf_union(parent: &mut [usize], a: usize, b: usize) {
    let ra = uf_find(parent, a);
    let rb = uf_find(parent, b);
    if ra != rb {
        parent[rb] = ra;
    }
}

fn clamp_box(x0: usize, y0: usize, x1: usize, y1: usize, pad: usize) -> BoxI {
    BoxI {
        x0: x0.saturating_sub(pad) as u16,
        y0: y0.saturating_sub(pad) as u16,
        x1: min(WIDTH, x1.saturating_add(pad)) as u16,
        y1: min(HEIGHT, y1.saturating_add(pad)) as u16,
    }
}

fn connected_boxes_from_mask(config: PixelCcConfig, scratch: &mut Scratch, use_raw_mask: bool) -> Vec<BoxI> {
    scratch.previous_runs.clear();
    scratch.current_runs.clear();
    scratch.recorded_runs.clear();
    scratch.parent.clear();

    for y in 0..HEIGHT {
        scratch.current_runs.clear();
        let row = y * WIDTH;
        let mut x = 0usize;
        let mut previous_start = 0usize;
        while x < WIDTH {
            while x < WIDTH
                && (if use_raw_mask {
                    scratch.mask[row + x] == 0
                } else {
                    scratch.post_c[row + x] == 0
                })
            {
                x += 1;
            }
            if x >= WIDTH {
                break;
            }
            let x0 = x;
            while x < WIDTH
                && (if use_raw_mask {
                    scratch.mask[row + x] != 0
                } else {
                    scratch.post_c[row + x] != 0
                })
            {
                x += 1;
            }
            let x1 = x;
            let label = scratch.parent.len();
            scratch.parent.push(label);
            while previous_start < scratch.previous_runs.len()
                && usize::from(scratch.previous_runs[previous_start].x1).saturating_add(1) < x0
            {
                previous_start += 1;
            }
            let mut p = previous_start;
            while p < scratch.previous_runs.len()
                && usize::from(scratch.previous_runs[p].x0) <= x1.saturating_add(1)
            {
                uf_union(&mut scratch.parent, label, scratch.previous_runs[p].label);
                p += 1;
            }
            let run = CclRun {
                x0: x0 as u16,
                x1: x1 as u16,
                label,
            };
            scratch.current_runs.push(run);
            scratch.recorded_runs.push(RecordedRun {
                y: y as u16,
                x0: x0 as u16,
                x1: x1 as u16,
                label,
            });
        }
        std::mem::swap(&mut scratch.previous_runs, &mut scratch.current_runs);
    }

    let mut components = vec![
        ComponentAcc {
            area: 0,
            min_x: u16::MAX,
            min_y: u16::MAX,
            max_x: 0,
            max_y: 0,
            used: false,
        };
        scratch.parent.len()
    ];
    for run in &scratch.recorded_runs {
        let root = uf_find(&mut scratch.parent, run.label);
        let component = &mut components[root];
        component.used = true;
        component.area = component.area.saturating_add(usize::from(run.x1 - run.x0));
        component.min_x = component.min_x.min(run.x0);
        component.min_y = component.min_y.min(run.y);
        component.max_x = component.max_x.max(run.x1.saturating_sub(1));
        component.max_y = component.max_y.max(run.y);
    }

    let mut out = Vec::new();
    for component in components {
        if !component.used || component.area < config.min_area {
            continue;
        }
        let width = usize::from(component.max_x - component.min_x + 1);
        let height = usize::from(component.max_y - component.min_y + 1);
        if width < config.min_side || height < config.min_side {
            continue;
        }
        let b = clamp_box(
            usize::from(component.min_x),
            usize::from(component.min_y),
            usize::from(component.max_x) + 1,
            usize::from(component.max_y) + 1,
            config.pad,
        );
        if config.max_box_area != 0 && b.area() > config.max_box_area {
            continue;
        }
        out.push(b);
    }
    out
}

fn boxes_touch_or_overlap(a: BoxI, b: BoxI, gap: usize) -> bool {
    let gap = gap as u16;
    !(a.x1.saturating_add(gap) < b.x0
        || b.x1.saturating_add(gap) < a.x0
        || a.y1.saturating_add(gap) < b.y0
        || b.y1.saturating_add(gap) < a.y0)
}

fn merge_boxes_with_gap(boxes: &mut Vec<BoxI>, gap: usize, max_merged_area: usize) {
    if gap == 0 || boxes.len() <= 1 {
        return;
    }
    let mut pending = std::mem::take(boxes);
    let mut changed = true;
    while changed {
        changed = false;
        let mut merged = Vec::with_capacity(pending.len());
        let mut used = vec![false; pending.len()];
        for i in 0..pending.len() {
            if used[i] {
                continue;
            }
            let mut current = pending[i];
            used[i] = true;
            let mut grew = true;
            while grew {
                grew = false;
                for j in 0..pending.len() {
                    if used[j] || !boxes_touch_or_overlap(current, pending[j], gap) {
                        continue;
                    }
                    let candidate = BoxI {
                        x0: current.x0.min(pending[j].x0),
                        y0: current.y0.min(pending[j].y0),
                        x1: current.x1.max(pending[j].x1),
                        y1: current.y1.max(pending[j].y1),
                    };
                    if max_merged_area != 0 && candidate.area() > max_merged_area {
                        continue;
                    }
                    current = candidate;
                    used[j] = true;
                    grew = true;
                    changed = true;
                }
            }
            merged.push(current);
        }
        pending = merged;
    }
    *boxes = pending;
}

fn merge_boxes_limited(boxes: &mut Vec<BoxI>, gap: usize, max_merged_area: usize) {
    if max_merged_area == 0 {
        return;
    }
    merge_boxes_with_gap(boxes, gap, max_merged_area);
}

fn tile_active_boxes(config: TileConfig, scratch: &mut Scratch) -> Vec<BoxI> {
    let tw = WIDTH.div_ceil(TILE);
    let th = HEIGHT.div_ceil(TILE);
    let tiles = tw * th;
    scratch.tile_active.resize(tiles, 0);
    scratch.tile_tmp.resize(tiles, 0);
    scratch.tile_visited.resize(tiles, 0);
    scratch.tile_stack.clear();

    for i in 0..tiles {
        scratch.tile_active[i] = if scratch.tile_active_counts[i] >= config.min_pixels {
            1
        } else {
            0
        };
    }

    if config.dilate_radius > 0 {
        scratch.tile_tmp.fill(0);
        let r = config.dilate_radius;
        for ty in 0..th {
            for tx in 0..tw {
                let mut active = 0u8;
                let y0 = ty.saturating_sub(r);
                let y1 = min(ty + r, th - 1);
                let x0 = tx.saturating_sub(r);
                let x1 = min(tx + r, tw - 1);
                'outer: for yy in y0..=y1 {
                    for xx in x0..=x1 {
                        if scratch.tile_active[yy * tw + xx] != 0 {
                            active = 1;
                            break 'outer;
                        }
                    }
                }
                scratch.tile_tmp[ty * tw + tx] = active;
            }
        }
        std::mem::swap(&mut scratch.tile_active, &mut scratch.tile_tmp);
    }

    scratch.tile_visited.fill(0);
    let mut boxes = Vec::new();
    for start in 0..tiles {
        if scratch.tile_active[start] == 0 || scratch.tile_visited[start] != 0 {
            continue;
        }
        scratch.tile_stack.clear();
        scratch.tile_stack.push(start);
        scratch.tile_visited[start] = 1;
        let mut min_tx = start % tw;
        let mut max_tx = min_tx;
        let mut min_ty = start / tw;
        let mut max_ty = min_ty;
        let mut count = 0usize;

        while let Some(index) = scratch.tile_stack.pop() {
            count += 1;
            let tx = index % tw;
            let ty = index / tw;
            min_tx = min_tx.min(tx);
            max_tx = max_tx.max(tx);
            min_ty = min_ty.min(ty);
            max_ty = max_ty.max(ty);

            let y0 = ty.saturating_sub(1);
            let y1 = min(ty + 1, th - 1);
            let x0 = tx.saturating_sub(1);
            let x1 = min(tx + 1, tw - 1);
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    let next = yy * tw + xx;
                    if next == index || scratch.tile_active[next] == 0 || scratch.tile_visited[next] != 0 {
                        continue;
                    }
                    scratch.tile_visited[next] = 1;
                    scratch.tile_stack.push(next);
                }
            }
        }

        if count < config.min_tiles {
            continue;
        }
        boxes.push(clamp_box(
            min_tx * TILE,
            min_ty * TILE,
            min((max_tx + 1) * TILE, WIDTH),
            min((max_ty + 1) * TILE, HEIGHT),
            config.pad,
        ));
    }

    if config.merge_gap > 0 {
        merge_boxes_with_gap(&mut boxes, config.merge_gap, 0);
    }
    boxes
}

fn tile_tree_feature(feature: i16, index: usize, scratch: &Scratch) -> f32 {
    match feature {
        0 => scratch.tree_count[index] as f32,
        1 => scratch.tree_range[index],
        2 => scratch.tree_mean[index],
        3 => scratch.tree_n3[index],
        4 => scratch.tree_n5[index],
        _ => 0.0,
    }
}

fn eval_tile_tree(index: usize, scratch: &Scratch) -> f32 {
    let mut node = 0usize;
    loop {
        let feature = CHEAP_TREE_FEATURE[node];
        if feature < 0 {
            return CHEAP_TREE_PROB_POS[node];
        }
        let value = tile_tree_feature(feature, index, scratch);
        node = if value <= CHEAP_TREE_THRESHOLD[node] {
            CHEAP_TREE_LEFT[node] as usize
        } else {
            CHEAP_TREE_RIGHT[node] as usize
        };
    }
}

fn tile_tree_run_boxes(src: &[u8], scratch: &mut Scratch) -> Vec<BoxI> {
    scratch.tree_count.resize(TREE_TILES, 0);
    scratch.tree_mean.resize(TREE_TILES, 0.0);
    scratch.tree_range.resize(TREE_TILES, 0.0);
    scratch.tree_n3.resize(TREE_TILES, 0.0);
    scratch.tree_n5.resize(TREE_TILES, 0.0);
    scratch.tree_active.resize(TREE_TILES, 0);
    scratch.tree_seed.resize(TREE_TILES, 0);
    scratch.tree_tmp.resize(TREE_TILES, 0);

    for ty in 0..TREE_ROWS {
        for tx in 0..TREE_COLS {
            let x0 = tx * TREE_TILE;
            let y0 = ty * TREE_TILE;
            let mut sum = 0u32;
            let mut min_value = u8::MAX;
            let mut max_value = 0u8;
            let mut mask_count = 0u16;

            for yy in 0..TREE_TILE {
                let y = y0 + yy;
                let row = y * WIDTH + x0;
                for xx in 0..TREE_TILE {
                    let x = x0 + xx;
                    let value = src[row + xx];
                    sum += value as u32;
                    min_value = min_value.min(value);
                    max_value = max_value.max(value);
                    if scratch.mask[y * WIDTH + x] != 0 {
                        mask_count += 1;
                    }
                }
            }

            let index = ty * TREE_COLS + tx;
            let mean = sum as f32 / 64.0;
            scratch.tree_count[index] = mask_count;
            scratch.tree_mean[index] = mean;
            scratch.tree_range[index] = max_value.saturating_sub(min_value) as f32;
            scratch.tree_active[index] = u8::from(mask_count >= 22);
        }
    }

    for ty in 0..TREE_ROWS {
        for tx in 0..TREE_COLS {
            let index = ty * TREE_COLS + tx;
            let y3_0 = ty.saturating_sub(1);
            let y3_1 = min(ty + 1, TREE_ROWS - 1);
            let x3_0 = tx.saturating_sub(1);
            let x3_1 = min(tx + 1, TREE_COLS - 1);
            let y5_0 = ty.saturating_sub(2);
            let y5_1 = min(ty + 2, TREE_ROWS - 1);
            let x5_0 = tx.saturating_sub(2);
            let x5_1 = min(tx + 2, TREE_COLS - 1);
            let mut n3 = 0.0;
            for yy in y3_0..=y3_1 {
                for xx in x3_0..=x3_1 {
                    let neighbor = yy * TREE_COLS + xx;
                    n3 += scratch.tree_active[neighbor] as f32;
                }
            }
            let mut n5 = 0.0;
            for yy in y5_0..=y5_1 {
                for xx in x5_0..=x5_1 {
                    let neighbor = yy * TREE_COLS + xx;
                    n5 += scratch.tree_active[neighbor] as f32;
                }
            }
            scratch.tree_n3[index] = n3;
            scratch.tree_n5[index] = n5;
        }
    }

    for index in 0..TREE_TILES {
        scratch.tree_seed[index] = u8::from(eval_tile_tree(index, scratch) >= 0.4);
    }

    scratch.tree_tmp.fill(0);
    for ty in 0..TREE_ROWS {
        for tx in 0..TREE_COLS {
            let y0 = ty.saturating_sub(1);
            let y1 = min(ty + 1, TREE_ROWS - 1);
            let x0 = tx.saturating_sub(1);
            let x1 = min(tx + 1, TREE_COLS - 1);
            let mut active = 0u8;
            'outer: for yy in y0..=y1 {
                for xx in x0..=x1 {
                    if scratch.tree_seed[yy * TREE_COLS + xx] != 0 {
                        active = 1;
                        break 'outer;
                    }
                }
            }
            scratch.tree_tmp[ty * TREE_COLS + tx] = active;
        }
    }

    let mut boxes = Vec::new();
    for ty in 0..TREE_ROWS {
        let mut tx = 0usize;
        while tx < TREE_COLS {
            while tx < TREE_COLS && scratch.tree_tmp[ty * TREE_COLS + tx] == 0 {
                tx += 1;
            }
            if tx >= TREE_COLS {
                break;
            }
            let start = tx;
            while tx < TREE_COLS && scratch.tree_tmp[ty * TREE_COLS + tx] != 0 {
                tx += 1;
            }
            boxes.push(BoxI {
                x0: (start * TREE_TILE) as u16,
                y0: (ty * TREE_TILE) as u16,
                x1: (tx * TREE_TILE) as u16,
                y1: ((ty + 1) * TREE_TILE) as u16,
            });
        }
    }
    boxes
}

fn run_variant(frame: &Frame, variant: RoiVariant, scratch: &mut Scratch) -> (Vec<BoxI>, StageUs) {
    let total_start = Instant::now();
    let mask_start = Instant::now();
    run_tile_mean_mask(&frame.gray, scratch);
    let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;

    let mut timing = StageUs {
        mask: mask_us,
        ..StageUs::default()
    };

    match variant {
        RoiVariant::Pixel { config, .. } => {
            let use_raw_mask = matches!(config.post, Post::None);
            if !use_raw_mask {
                let post_start = Instant::now();
                let _ = postprocess_from_mask(config.post, scratch);
                timing.base_post = post_start.elapsed().as_secs_f64() * 1_000_000.0;
            }
            let ccl_start = Instant::now();
            let mut boxes = connected_boxes_from_mask(config, scratch, use_raw_mask);
            timing.base_ccl = ccl_start.elapsed().as_secs_f64() * 1_000_000.0;
            if config.merge_gap > 0 {
                let merge_start = Instant::now();
                merge_boxes_with_gap(&mut boxes, config.merge_gap, config.max_box_area);
                timing.merge = merge_start.elapsed().as_secs_f64() * 1_000_000.0;
            }
            timing.total = total_start.elapsed().as_secs_f64() * 1_000_000.0;
            (boxes, timing)
        }
        RoiVariant::Tile { config, .. } => {
            let ccl_start = Instant::now();
            let boxes = tile_active_boxes(config, scratch);
            timing.base_ccl = ccl_start.elapsed().as_secs_f64() * 1_000_000.0;
            timing.total = total_start.elapsed().as_secs_f64() * 1_000_000.0;
            (boxes, timing)
        }
        RoiVariant::TileTree { .. } => {
            let roi_start = Instant::now();
            let boxes = tile_tree_run_boxes(&frame.gray, scratch);
            timing.base_ccl = roi_start.elapsed().as_secs_f64() * 1_000_000.0;
            timing.total = total_start.elapsed().as_secs_f64() * 1_000_000.0;
            (boxes, timing)
        }
        RoiVariant::Hybrid {
            base,
            supplement,
            limited_merge_gap,
            limited_merge_max_area,
            ..
        } => {
            let post_start = Instant::now();
            let _ = postprocess_from_mask(base.post, scratch);
            timing.base_post = post_start.elapsed().as_secs_f64() * 1_000_000.0;
            let ccl_start = Instant::now();
            let mut boxes = connected_boxes_from_mask(base, scratch, false);
            timing.base_ccl = ccl_start.elapsed().as_secs_f64() * 1_000_000.0;

            let supp_post_start = Instant::now();
            let _ = postprocess_from_mask(supplement.post, scratch);
            timing.supplement_post = supp_post_start.elapsed().as_secs_f64() * 1_000_000.0;
            let supp_ccl_start = Instant::now();
            let supplement_boxes = connected_boxes_from_mask(supplement, scratch, false);
            timing.supplement_ccl = supp_ccl_start.elapsed().as_secs_f64() * 1_000_000.0;
            boxes.extend(supplement_boxes);

            let merge_start = Instant::now();
            merge_boxes_limited(&mut boxes, limited_merge_gap, limited_merge_max_area);
            timing.merge = merge_start.elapsed().as_secs_f64() * 1_000_000.0;
            timing.total = total_start.elapsed().as_secs_f64() * 1_000_000.0;
            (boxes, timing)
        }
    }
}

fn score_boxes(frame: &Frame, boxes: &[BoxI], scratch: &mut Scratch) -> Score {
    scratch.roi_mask.resize(PIXELS, 0);
    scratch.roi_mask.fill(0);
    for b in boxes {
        for y in usize::from(b.y0)..usize::from(b.y1) {
            let start = y * WIDTH + usize::from(b.x0);
            let end = y * WIDTH + usize::from(b.x1);
            scratch.roi_mask[start..end].fill(1);
        }
    }

    scratch.tag_hits.resize(frame.tag_pixels.len(), 0);
    scratch.tag_hits.fill(0);
    let mut roi_pixels = 0usize;
    let mut tp = 0usize;
    let mut expected_box_hit = 0usize;
    for i in 0..PIXELS {
        if scratch.roi_mask[i] == 0 {
            continue;
        }
        roi_pixels += 1;
        if frame.expected_box_mask[i] != 0 {
            expected_box_hit += 1;
        }
        let label = frame.tag_labels[i];
        if label > 0 {
            tp += 1;
            let index = usize::from(label - 1);
            if let Some(hit) = scratch.tag_hits.get_mut(index) {
                *hit += 1;
            }
        }
    }
    let oracle_pixels: usize = frame.tag_pixels.iter().sum();
    let fp = roi_pixels.saturating_sub(tp);
    let outside_expected_box = roi_pixels.saturating_sub(expected_box_hit);
    let mut tags_total = 0usize;
    let mut tags50 = 0usize;
    let mut tags90 = 0usize;
    let mut tags99 = 0usize;
    let mut min_cover = usize::MAX;
    let mut cover_sum = 0usize;
    for (index, pixels) in frame.tag_pixels.iter().copied().enumerate() {
        if pixels == 0 {
            continue;
        }
        tags_total += 1;
        let cover = scratch.tag_hits[index].saturating_mul(1000) / pixels;
        cover_sum += cover;
        if cover >= 500 {
            tags50 += 1;
        }
        if cover >= 900 {
            tags90 += 1;
        }
        if cover >= 990 {
            tags99 += 1;
        }
        min_cover = min_cover.min(cover);
    }
    let fp_density = fp as f64 / PIXELS as f64;
    let area_ratio = if oracle_pixels == 0 {
        0.0
    } else {
        roi_pixels as f64 / oracle_pixels as f64
    };
    let expected_box_precision = expected_box_hit as f64 / roi_pixels.max(1) as f64;
    let outside_expected_box_ratio = outside_expected_box as f64 / frame.expected_box_pixels.max(1) as f64;
    let tag90_rate = tags90 as f64 / tags_total.max(1) as f64;
    let avg_cover = cover_sum as f64 / tags_total.max(1) as f64 / 1000.0;
    let strict_score = tag90_rate.powi(16)
        * avg_cover
        * expected_box_precision.powi(2)
        / (1.0 + outside_expected_box_ratio);
    Score {
        oracle_pixels,
        expected_box_pixels: frame.expected_box_pixels,
        roi_pixels,
        true_positive_pixels: tp,
        false_positive_pixels: fp,
        expected_box_hit_pixels: expected_box_hit,
        outside_expected_box_pixels: outside_expected_box,
        tags_total,
        tags_covered50: tags50,
        tags_covered90: tags90,
        tags_covered99: tags99,
        min_tag_cover_x1000: if min_cover == usize::MAX { 0 } else { min_cover },
        fp_density_sum: fp_density,
        area_ratio_sum: area_ratio,
        outside_expected_box_ratio_sum: outside_expected_box_ratio,
        strict_score_sum: strict_score,
        roi_count_sum: boxes.len(),
        max_roi_count: boxes.len(),
        frames: 1,
    }
}

fn add_score(total: &mut Score, frame: Score) {
    total.oracle_pixels += frame.oracle_pixels;
    total.expected_box_pixels += frame.expected_box_pixels;
    total.roi_pixels += frame.roi_pixels;
    total.true_positive_pixels += frame.true_positive_pixels;
    total.false_positive_pixels += frame.false_positive_pixels;
    total.expected_box_hit_pixels += frame.expected_box_hit_pixels;
    total.outside_expected_box_pixels += frame.outside_expected_box_pixels;
    total.tags_total += frame.tags_total;
    total.tags_covered50 += frame.tags_covered50;
    total.tags_covered90 += frame.tags_covered90;
    total.tags_covered99 += frame.tags_covered99;
    total.min_tag_cover_x1000 = if total.frames == 0 {
        frame.min_tag_cover_x1000
    } else {
        total.min_tag_cover_x1000.min(frame.min_tag_cover_x1000)
    };
    total.fp_density_sum += frame.fp_density_sum;
    total.area_ratio_sum += frame.area_ratio_sum;
    total.outside_expected_box_ratio_sum += frame.outside_expected_box_ratio_sum;
    total.strict_score_sum += frame.strict_score_sum;
    total.roi_count_sum += frame.roi_count_sum;
    total.max_roi_count = total.max_roi_count.max(frame.max_roi_count);
    total.frames += 1;
}

fn print_score(variant: &str, score: &Score) {
    let precision = score.true_positive_pixels as f64 / score.roi_pixels.max(1) as f64;
    let recall = score.true_positive_pixels as f64 / score.oracle_pixels.max(1) as f64;
    let union = score
        .oracle_pixels
        .saturating_add(score.roi_pixels)
        .saturating_sub(score.true_positive_pixels);
    let iou = score.true_positive_pixels as f64 / union.max(1) as f64;
    let f1 = (2 * score.true_positive_pixels) as f64
        / score.oracle_pixels.saturating_add(score.roi_pixels).max(1) as f64;
    let expected_box_precision = score.expected_box_hit_pixels as f64 / score.roi_pixels.max(1) as f64;
    let expected_box_recall =
        score.expected_box_hit_pixels as f64 / score.expected_box_pixels.max(1) as f64;
    let outside_expected_box_ratio =
        score.outside_expected_box_pixels as f64 / score.expected_box_pixels.max(1) as f64;
    let tag90_rate = score.tags_covered90 as f64 / score.tags_total.max(1) as f64;
    let strict_score_suite =
        tag90_rate.powi(32) * expected_box_precision.powi(2) / (1.0 + outside_expected_box_ratio);
    println!(
        "{variant},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.3},{:.6},{:.6},{:.3},{},{:.6},{:.6},{:.3},{:.3},{:.3},{}",
        score.frames,
        score.tags_total,
        score.tags_covered50,
        score.tags_covered90,
        score.tags_covered99,
        precision,
        recall,
        iou,
        f1,
        score.fp_density_sum / score.frames.max(1) as f64,
        score.area_ratio_sum / score.frames.max(1) as f64,
        expected_box_precision,
        expected_box_recall,
        score.outside_expected_box_ratio_sum / score.frames.max(1) as f64,
        score.outside_expected_box_pixels,
        score.strict_score_sum / score.frames.max(1) as f64,
        strict_score_suite,
        score.roi_count_sum as f64 / score.frames.max(1) as f64,
        score.max_roi_count,
        score.min_tag_cover_x1000 as f64 / 1000.0,
        score.false_positive_pixels
    );
}

fn parse_corners(text: &str) -> Vec<[(i32, i32); 4]> {
    let mut out = Vec::new();
    if text.trim().is_empty() {
        return out;
    }
    for quad_text in text.trim().split(';') {
        let mut points = [(0i32, 0i32); 4];
        let mut count = 0usize;
        for point_text in quad_text.split('|') {
            let mut parts = point_text.split(':');
            let Some(x_text) = parts.next() else { continue };
            let Some(y_text) = parts.next() else { continue };
            if count < 4 {
                points[count] = (x_text.parse().unwrap_or(0), y_text.parse().unwrap_or(0));
            }
            count += 1;
        }
        if count == 4 {
            out.push(points);
        }
    }
    out
}

fn point_in_quad(px: f32, py: f32, quad: &[(i32, i32); 4]) -> bool {
    let mut has_positive = false;
    let mut has_negative = false;
    for i in 0..4 {
        let (ax, ay) = quad[i];
        let (bx, by) = quad[(i + 1) & 3];
        let cross = (bx - ax) as f32 * (py - ay as f32) - (by - ay) as f32 * (px - ax as f32);
        if cross > 0.0 {
            has_positive = true;
        } else if cross < 0.0 {
            has_negative = true;
        }
        if has_positive && has_negative {
            return false;
        }
    }
    true
}

fn build_oracle(suite_root: &str, label: &str) -> Result<(Vec<u16>, Vec<usize>, Vec<u8>, usize), Box<dyn std::error::Error>> {
    let path = format!("{suite_root}/frames/{label}/detections.csv");
    let text = fs::read_to_string(&path)?;
    let mut lines = text.lines();
    let _ = lines.next();
    let line = lines.next().unwrap_or("");
    let fields: Vec<&str> = line.split(',').collect();
    let corners = fields.get(5).copied().unwrap_or("");
    let quads = parse_corners(corners);
    let mut labels = vec![0u16; PIXELS];
    let mut expected_box_mask = vec![0u8; PIXELS];
    let mut tag_pixels = vec![0usize; quads.len()];
    for (index, quad) in quads.iter().enumerate() {
        let label_value = (index + 1).min(u16::MAX as usize) as u16;
        let min_x = quad.iter().map(|p| p.0).min().unwrap_or(0).clamp(0, (WIDTH - 1) as i32) as usize;
        let max_x = quad.iter().map(|p| p.0).max().unwrap_or(0).clamp(0, (WIDTH - 1) as i32) as usize;
        let min_y = quad.iter().map(|p| p.1).min().unwrap_or(0).clamp(0, (HEIGHT - 1) as i32) as usize;
        let max_y = quad.iter().map(|p| p.1).max().unwrap_or(0).clamp(0, (HEIGHT - 1) as i32) as usize;
        for y in min_y..=max_y {
            let start = y * WIDTH + min_x;
            let end = y * WIDTH + max_x + 1;
            expected_box_mask[start..end].fill(1);
        }
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let offset = y * WIDTH + x;
                if labels[offset] != 0 {
                    continue;
                }
                if point_in_quad(x as f32 + 0.5, y as f32 + 0.5, quad) {
                    labels[offset] = label_value;
                    tag_pixels[index] += 1;
                }
            }
        }
    }
    let expected_box_pixels = expected_box_mask.iter().map(|v| usize::from(*v)).sum();
    Ok((labels, tag_pixels, expected_box_mask, expected_box_pixels))
}

fn load_frames(raw_root: &str, suite_root: &str) -> Result<Vec<Frame>, Box<dyn std::error::Error>> {
    let mut frames = Vec::new();
    for label in cap_g5_labels() {
        let raw_path = format!("{raw_root}/{label}.gray.raw");
        let gray = fs::read(&raw_path)?;
        if gray.len() != PIXELS {
            return Err(format!("{raw_path} has {} bytes, expected {PIXELS}", gray.len()).into());
        }
        let (tag_labels, tag_pixels, expected_box_mask, expected_box_pixels) = build_oracle(suite_root, &label)?;
        frames.push(Frame {
            gray,
            tag_labels,
            tag_pixels,
            expected_box_mask,
            expected_box_pixels,
        });
    }
    Ok(frames)
}

fn clear_samples(scratch: &mut Scratch) {
    scratch.total_samples.clear();
    scratch.mask_samples.clear();
    scratch.roi_samples.clear();
    scratch.base_post_samples.clear();
    scratch.base_ccl_samples.clear();
    scratch.supplement_post_samples.clear();
    scratch.supplement_ccl_samples.clear();
    scratch.merge_samples.clear();
}

fn push_timing(scratch: &mut Scratch, timing: StageUs) {
    scratch.total_samples.push(timing.total);
    scratch.mask_samples.push(timing.mask);
    scratch.roi_samples.push(timing.total - timing.mask);
    scratch.base_post_samples.push(timing.base_post);
    scratch.base_ccl_samples.push(timing.base_ccl);
    scratch.supplement_post_samples.push(timing.supplement_post);
    scratch.supplement_ccl_samples.push(timing.supplement_ccl);
    scratch.merge_samples.push(timing.merge);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut raw_root = "testing/aruco16h5_webcam_cases".to_string();
    let mut suite_root = "testing/detector_registry/mask_oracle_suite_20260605".to_string();
    let mut repeats = 100usize;
    let mut warmup = 3usize;
    let mut variant_names = Vec::new();
    let mut pin_cpu = None;
    let mut mlock = false;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--raw-root" => raw_root = args.next().ok_or("missing --raw-root value")?,
            "--suite" => suite_root = args.next().ok_or("missing --suite value")?,
            "--repeats" => repeats = args.next().ok_or("missing --repeats value")?.parse()?,
            "--warmup" => warmup = args.next().ok_or("missing --warmup value")?.parse()?,
            "--variant" => variant_names.push(args.next().ok_or("missing --variant value")?),
            "--pin-cpu" => pin_cpu = Some(args.next().ok_or("missing --pin-cpu value")?.parse()?),
            "--mlock" => mlock = true,
            other => return Err(format!("unknown arg {other}").into()),
        }
    }

    if let Some(cpu) = pin_cpu {
        if let Err(err) = pin_to_cpu(cpu) {
            eprintln!("pin_cpu_failed={err}");
        }
    }
    if mlock {
        if let Err(err) = lock_memory_pages() {
            eprintln!("mlock_failed={err}");
        }
    }

    let variants = variants_from_args(&variant_names)?;
    let frames = load_frames(&raw_root, &suite_root)?;
    let mut scratch = Scratch::default();

    println!(
        "target_arch={},frames={},repeats={},pixels={},mask=tilemean_t32_r1_thr8_range12_neon",
        std::env::consts::ARCH,
        frames.len(),
        repeats,
        PIXELS
    );
    println!("score_variant,frames,tags_total,tags_covered50,tags_covered90,tags_covered99,precision,recall,iou,f1,avg_fp_density,avg_area_ratio,expected_box_precision,expected_box_recall,avg_outside_expected_box_ratio,sum_outside_expected_box_pixels,strict_score_avg,strict_score_suite,avg_roi_count,max_roi_count,min_tag_cover,sum_false_positive_pixels");
    println!("timing_variant,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");

    for variant in variants {
        let mut score_total = Score::default();
        for frame in &frames {
            let (boxes, _) = run_variant(frame, variant, &mut scratch);
            let score = score_boxes(frame, &boxes, &mut scratch);
            add_score(&mut score_total, score);
        }
        print_score(variant.name(), &score_total);

        for _ in 0..warmup {
            for frame in &frames {
                let (boxes, _) = run_variant(frame, variant, &mut scratch);
                std::hint::black_box(boxes.len());
            }
        }
        clear_samples(&mut scratch);
        for _ in 0..repeats {
            for frame in &frames {
                let (boxes, timing) = run_variant(frame, variant, &mut scratch);
                std::hint::black_box(boxes.len());
                push_timing(&mut scratch, timing);
            }
        }
        print_timing(variant.name(), "total_mask_plus_roi", &scratch.total_samples);
        print_timing(variant.name(), "mask_neon_tilemean", &scratch.mask_samples);
        print_timing(variant.name(), "roi_total", &scratch.roi_samples);
        print_timing(variant.name(), "base_postprocess", &scratch.base_post_samples);
        print_timing(variant.name(), "base_ccl_boxes", &scratch.base_ccl_samples);
        print_timing(
            variant.name(),
            "supplement_postprocess",
            &scratch.supplement_post_samples,
        );
        print_timing(
            variant.name(),
            "supplement_ccl_boxes",
            &scratch.supplement_ccl_samples,
        );
        print_timing(variant.name(), "bounded_merge", &scratch.merge_samples);
    }
    Ok(())
}
