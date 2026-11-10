//! The `sampling.grid` cases: the grid-centre, cell, homography-grid, dense
//! remap and patch samplers of eidos-sampling (the reference and this build's
//! CPU path, tight and strided) against the GPU path, byte for byte.
//!
//! A job is listed with whether the CPU must refuse it (a non-finite
//! coordinate where the op checks, a tap outside the image under `Skip`, a
//! denominator of zero, an invalid grid); the CPU half asserts that, so no
//! job passes because both sides refused it, and a refused job compares as
//! the [`REFUSED`](super::filter_ops) marker. The job lists walk the CPU's
//! routes: clamp bilinear lanes and per-point sampling, the column-sum and
//! per-cell Mean/Clamp routes and the generic cell loop, identity,
//! half-pixel and single-row remap rows, coordinates past the lane limit,
//! coordinates that saturate, subnormal and negative-zero coordinates, and
//! every border. An input's own grey image runs the full list; the other
//! luma layouts run the first two jobs.

use eidos_frame::{LumaPolicy, luma_source};
use eidos_sampling::{
    BorderMode, CellSamplerMode, DenseRemapMap, GridSampler, InterpolationKernel, LumaGridSampler,
    LumaPatchExtractor, LumaRemapper, PatchOrigin, RemapPoint, SamplePoint, SampleSize,
    sample_cell_grid_luma_into, sample_grid_luma_centers_into,
    sample_homography_grid_luma_centers_into,
};

use super::filter_ops::{Variant, cases, frame_for, outcome, variants};
use super::motion::{both_routes, xorshift};
use super::{Input, Output};

#[cfg(feature = "gpu")]
use super::filter_ops::luma_image;
#[cfg(feature = "gpu")]
use eidos_daedalus::gpu::GpuSampling;

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

use BorderMode::{Clamp, Constant, Mirror, Reflect101, Repeat, Skip, Transparent};
use CellSamplerMode::{AdaptiveThreshold, Majority, Max, Mean, Min};
use InterpolationKernel::{Bicubic, Bilinear, Lanczos, Nearest};

const BORDERS: [BorderMode; 7] = [
    Clamp,
    Constant(77),
    Mirror,
    Repeat,
    Reflect101,
    Transparent,
    Skip,
];
/// Enough borders for the modes and matrices past the first.
const FEW_BORDERS: [BorderMode; 4] = [Clamp, Constant(77), Mirror, Skip];

/// Images in every shape: one row, one column, not a multiple of the word.
pub(super) fn sampling_inputs() -> Vec<Input> {
    let mut seed = 0x1f83_d9ab_fb41_bd6bu64;
    [
        (1, 1),
        (3, 1),
        (1, 5),
        (2, 2),
        (4, 4),
        (5, 4),
        (8, 6),
        (17, 9),
        (31, 22),
    ]
    .iter()
    .map(|&(w, h): &(usize, usize)| {
        let grey = (0..w * h)
            .map(|i| match xorshift(&mut seed) % 7 {
                0 => 0,
                1 => 255,
                _ => ((i * 13) as u64 ^ xorshift(&mut seed) >> 16) as u8,
            })
            .collect();
        Input::grey(format!("noise {w}x{h}"), w, h, grey)
    })
    .chain(std::iter::once(crafted_input()))
    .collect()
}

/// Pixels the crafted jobs read on row 0: `(0, 3)` at x 0 and 1, `(7, 14)`
/// at x 2 and 3, where a coordinate an f32 ulp apart or a product rounded
/// on its own changes the sample.
fn crafted_input() -> Input {
    let (w, h) = (6, 2);
    let grey = vec![0, 3, 7, 14, 200, 90, 31, 64, 129, 250, 5, 180];
    Input::grey(format!("crafted {w}x{h}"), w, h, grey)
}

#[derive(Clone)]
enum Op {
    Grid {
        grid: GridSampler,
        interpolation: InterpolationKernel,
    },
    Points(Vec<SamplePoint>),
    Cells {
        mode: CellSamplerMode,
        grid: GridSampler,
        cell: SampleSize,
    },
    Homography {
        matrix: [[f32; 3]; 3],
        grid: GridSampler,
        interpolation: InterpolationKernel,
    },
    Nearest(DenseRemapMap),
    Linear(DenseRemapMap),
    Patch {
        origin: PatchOrigin,
        size: SampleSize,
    },
}

/// One call of a sampler, with whether the CPU must refuse it.
#[derive(Clone)]
struct Job {
    op: Op,
    border: BorderMode,
    refused: bool,
}

fn g(x: f32, y: f32, step_x: f32, step_y: f32, cells_x: usize, cells_y: usize) -> GridSampler {
    GridSampler {
        origin: SamplePoint { x, y },
        step_x,
        step_y,
        cells_x,
        cells_y,
    }
}

fn size(width: usize, height: usize) -> SampleSize {
    SampleSize { width, height }
}

/// Whether a coordinate names a pixel outside a side of `len`.
fn outside(i: i32, len: usize) -> bool {
    i < 0 || i as i64 >= len as i64
}

/// Whether the nearest tap of a coordinate is outside.
fn nearest_outside(v: f32, len: usize) -> bool {
    outside(v.round() as i32, len)
}

/// Whether either bilinear tap of a coordinate is outside.
fn linear_outside(v: f32, len: usize) -> bool {
    let low = v.floor() as i32;
    outside(low, len) || outside(low.saturating_add(1), len)
}

/// Whether a bilinear sample at the point refuses: a non-finite coordinate,
/// or, under `Skip`, a tap outside.
fn linear_refused(point: (f32, f32), (w, h): (usize, usize), border: BorderMode) -> bool {
    !point.0.is_finite()
        || !point.1.is_finite()
        || (border == Skip && (linear_outside(point.0, w) || linear_outside(point.1, h)))
}

/// Whether a nearest grid sample refuses: a non-finite coordinate, or,
/// under `Skip`, a tap outside.
fn nearest_refused(point: (f32, f32), (w, h): (usize, usize), border: BorderMode) -> bool {
    !point.0.is_finite()
        || !point.1.is_finite()
        || (border == Skip && (nearest_outside(point.0, w) || nearest_outside(point.1, h)))
}

fn grid_centres(grid: GridSampler) -> Vec<(f32, f32)> {
    let mut points = Vec::with_capacity(grid.cells_x * grid.cells_y);
    for y in 0..grid.cells_y {
        for x in 0..grid.cells_x {
            points.push((
                grid.origin.x + (x as f32 + 0.5) * grid.step_x,
                grid.origin.y + (y as f32 + 0.5) * grid.step_y,
            ));
        }
    }
    points
}

fn point_grids(w: usize, h: usize) -> Vec<GridSampler> {
    let (cw, ch) = (w.min(9) + 1, h.min(7) + 1);
    let tiny = f32::from_bits(0x0000_0400);
    let negative_tiny = f32::from_bits(0x8000_0400);
    vec![
        g(0.2, 0.3, 0.77, 0.66, cw, ch),
        g(-0.5, -0.5, 1.0, 1.0, w.min(12), h.min(8)),
        g(0.0, 0.0, 1.0, 1.0, w.min(12), h.min(8)),
        g(w as f32 / 2.0 - 0.5, h as f32 / 2.0 - 0.5, 0.1, 0.1, 2, 2),
        g(-3.4, -2.6, 1.3, 1.7, cw + 2, ch + 1),
        g(w as f32 + 1.5, h as f32 + 1.5, -1.25, -0.75, 8, 6),
        g(3.0e9, -3.0e9, 0.5, 0.5, 3, 2),
        g(1.0e7, 2.0, 1.0, 0.25, 4, 3),
        g(f32::NAN, 1.0, 1.0, 1.0, 2, 2),
        g(f32::INFINITY, f32::NEG_INFINITY, 1.0, 1.0, 2, 2),
        g(0.0, 0.0, 1.0e38, 1.0e38, 20, 1),
        g(negative_tiny, negative_tiny, 0.0, 0.0, 3, 2),
        g(tiny, -0.0, 0.0, 0.0, 3, 2),
        g(-0.0, tiny, 0.0, 0.0, 2, 1),
    ]
}

fn grid_jobs(w: usize, h: usize) -> Vec<Job> {
    let mut out = Vec::new();
    for grid in point_grids(w, h) {
        for border in BORDERS {
            for interpolation in [Bilinear, Nearest] {
                let refused = grid_centres(grid).into_iter().any(|point| {
                    if interpolation == Bilinear {
                        linear_refused(point, (w, h), border)
                    } else {
                        nearest_refused(point, (w, h), border)
                    }
                });
                out.push(Job {
                    op: Op::Grid {
                        grid,
                        interpolation,
                    },
                    border,
                    refused,
                });
            }
        }
    }
    for (grid, interpolation) in [
        (g(0.0, 0.0, 1.0, 1.0, 0, 3), Bilinear),
        (g(0.0, 0.0, 1.0, 1.0, 3, 0), Nearest),
        (g(0.0, 0.0, f32::NAN, 1.0, 2, 2), Bilinear),
        (g(0.0, 0.0, 1.0, f32::INFINITY, 2, 2), Nearest),
        (g(0.0, 0.0, 1.0, 1.0, 2, 2), Bicubic { a_milli: -500 }),
        (g(0.0, 0.0, 1.0, 1.0, 2, 2), Lanczos { lobes: 3 }),
    ] {
        out.push(Job {
            op: Op::Grid {
                grid,
                interpolation,
            },
            border: Clamp,
            refused: true,
        });
    }
    if w * h >= LARGE_AREA {
        out.push(Job {
            op: Op::Grid {
                grid: large_grid(),
                interpolation: Bilinear,
            },
            border: Clamp,
            refused: false,
        });
    }
    out
}

/// `sample_points_bilinear`: the grid jobs' points, one per output.
fn point_jobs(w: usize, h: usize) -> Vec<Job> {
    let mut out = Vec::new();
    for grid in point_grids(w, h) {
        for border in BORDERS {
            let points: Vec<SamplePoint> = grid_centres(grid)
                .into_iter()
                .map(|(x, y)| SamplePoint { x, y })
                .collect();
            let refused = points
                .iter()
                .any(|p| linear_refused((p.x, p.y), (w, h), border));
            out.push(Job {
                op: Op::Points(points),
                border,
                refused,
            });
        }
    }
    out.push(Job {
        op: Op::Points(Vec::new()),
        border: Skip,
        refused: false,
    });
    out
}

/// The cell grids: a column-sum Mean grid, one too sparse for it, 1x1 cells,
/// cells wider than the image, more rows than the column sums hold.
fn cell_specs(w: usize, h: usize) -> Vec<(GridSampler, SampleSize)> {
    vec![
        (
            g(-0.2, 0.4, 2.3, 1.7, w.min(8) + 2, h.min(5) + 1),
            size(3, 2),
        ),
        (g(-1.5, -1.5, 3.0, 3.0, 2, 2), size(2, 2)),
        (g(-2.6, 1.2, 1.4, -0.6, 3, 4), size(1, 1)),
        (g(0.4, 0.4, 1.0, 1.0, 2, 2), size(w + 2, h + 2)),
        (g(0.0, -1.0, 2.0, 1.0, 2, 2), size(3, 258)),
    ]
}

const MODES: [CellSamplerMode; 9] = [
    Mean,
    Majority { threshold: 128 },
    Majority { threshold: 0 },
    Majority { threshold: 255 },
    Min,
    Max,
    AdaptiveThreshold { offset: 5 },
    AdaptiveThreshold { offset: -40 },
    AdaptiveThreshold { offset: i16::MIN },
];

fn cell_origin(grid: GridSampler, x: usize, y: usize) -> (i32, i32) {
    (
        (grid.origin.x + x as f32 * grid.step_x).round() as i32,
        (grid.origin.y + y as f32 * grid.step_y).round() as i32,
    )
}

fn cell_refused(
    grid: GridSampler,
    cell: SampleSize,
    (w, h): (usize, usize),
    border: BorderMode,
) -> bool {
    if border != Skip {
        return false;
    }
    (0..grid.cells_y).any(|y| {
        (0..grid.cells_x).any(|x| {
            let (ox, oy) = cell_origin(grid, x, y);
            (0..cell.height).any(|yy| {
                (0..cell.width).any(|xx| {
                    outside(ox.saturating_add(xx as i32), w)
                        || outside(oy.saturating_add(yy as i32), h)
                })
            })
        })
    })
}

fn cell_jobs(w: usize, h: usize) -> Vec<Job> {
    let mut out = Vec::new();
    for (spec, (grid, cell)) in cell_specs(w, h).into_iter().enumerate() {
        for (i, &mode) in MODES.iter().enumerate() {
            let borders: &[BorderMode] = if i == 0 { &BORDERS } else { &FEW_BORDERS };
            for &border in borders {
                // The tall cell runs Mean only, the route it selects.
                if spec == 4 && mode != Mean {
                    continue;
                }
                out.push(Job {
                    op: Op::Cells { mode, grid, cell },
                    border,
                    refused: cell_refused(grid, cell, (w, h), border),
                });
            }
        }
    }
    // Saturated origins: every route saturates the offsets.
    for grid in [
        g(2_147_483_648.0, -2_147_483_648.0, 0.0, 0.0, 2, 2),
        g(-2_147_483_648.0, 2_147_483_648.0, 0.0, 0.0, 2, 2),
        g(2_147_483_520.0, -2_147_483_648.0, 64.0, 0.0, 2, 2),
    ] {
        for mode in MODES {
            for border in BORDERS {
                out.push(Job {
                    op: Op::Cells {
                        mode,
                        grid,
                        cell: size(3, 3),
                    },
                    border,
                    refused: cell_refused(grid, size(3, 3), (w, h), border),
                });
            }
        }
    }
    for (grid, cell) in [
        (g(0.0, 0.0, 1.0, 1.0, 0, 2), size(2, 2)),
        (g(0.0, 0.0, f32::NAN, 1.0, 2, 2), size(2, 2)),
        (g(0.0, 0.0, 1.0, 1.0, 2, 2), size(0, 2)),
        (g(0.0, 0.0, 1.0, 1.0, 2, 2), size(2, 0)),
    ] {
        out.push(Job {
            op: Op::Cells {
                mode: Mean,
                grid,
                cell,
            },
            border: Clamp,
            refused: true,
        });
    }
    if w * h >= LARGE_AREA {
        for (mode, border) in [(Mean, Clamp), (Majority { threshold: 90 }, Mirror)] {
            out.push(Job {
                op: Op::Cells {
                    mode,
                    grid: large_grid(),
                    cell: size(2, 2),
                },
                border,
                refused: false,
            });
        }
    }
    out
}

/// Past this source area one job per op has an output of several workgroups.
const LARGE_AREA: usize = 600;

fn large_grid() -> GridSampler {
    g(0.1, 0.2, 0.75, 0.7, 40, 30)
}

const IDENTITY: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

const MATRICES: [[[f32; 3]; 3]; 4] = [
    IDENTITY,
    [[1.0, 0.0, 3.5], [0.0, 1.0, -2.25], [0.0, 0.0, 1.0]],
    [[1.0, 0.02, 0.25], [0.01, 1.0, 0.5], [0.0002, 0.0001, 1.0]],
    [[0.8, -0.6, 1.3], [0.6, 0.8, -0.7], [0.0, 0.0, 1.0]],
];

/// The points of a homography grid, the CPU's fixed-point arithmetic written
/// out, or `None` when the first centre is not finite or a denominator is
/// zero.
fn homography_points(matrix: [[f32; 3]; 3], grid: GridSampler) -> Option<Vec<(f32, f32)>> {
    let q = |v: f32| (v * 65536.0).round() as i64;
    let fixed = matrix.map(|row| row.map(q));
    let (first_x, first_y) = (
        grid.origin.x + 0.5 * grid.step_x,
        grid.origin.y + 0.5 * grid.step_y,
    );
    if !first_x.is_finite() || !first_y.is_finite() {
        return None;
    }
    let start_x = q(first_x);
    let start_y = q(first_y);
    let step_x = q(grid.step_x);
    let step_y = q(grid.step_y);
    let mut out = Vec::with_capacity(grid.cells_x * grid.cells_y);
    for y in 0..grid.cells_y {
        let yq = start_y.saturating_add((y as i64).saturating_mul(step_y));
        let row = |k: usize, xq: i64| {
            i128::from(fixed[k][0]) * i128::from(xq)
                + i128::from(fixed[k][1]) * i128::from(yq)
                + i128::from(fixed[k][2]) * 65536
        };
        for x in 0..grid.cells_x {
            let xq = i128::from(start_x) + x as i128 * i128::from(step_x);
            let at = |k: usize| row(k, 0) + i128::from(fixed[k][0]) * xq;
            let (nx, ny, den) = (at(0), at(1), at(2));
            if den == 0 {
                return None;
            }
            out.push((
                (nx as f64 / den as f64) as f32,
                (ny as f64 / den as f64) as f32,
            ));
        }
    }
    Some(out)
}

fn homography_jobs(w: usize, h: usize) -> Vec<Job> {
    let (cw, ch) = (w.min(8), h.min(6));
    let grids = [
        g(0.0, 0.0, 1.0, 1.0, cw, ch),
        g(-1.7, 2.3, 0.6, 1.2, 5, 4),
        g(50.0, -80.0, 3.5, 2.5, 3, 3),
    ];
    let mut out = Vec::new();
    for (mi, matrix) in MATRICES.into_iter().enumerate() {
        for grid in grids {
            let borders: &[BorderMode] = if mi == 0 { &BORDERS } else { &FEW_BORDERS };
            for &border in borders {
                for interpolation in [Bilinear, Nearest] {
                    let refused = homography_points(matrix, grid).is_none_or(|points| {
                        points.into_iter().any(|point| {
                            if interpolation == Bilinear {
                                linear_refused(point, (w, h), border)
                            } else {
                                nearest_refused(point, (w, h), border)
                            }
                        })
                    });
                    out.push(Job {
                        op: Op::Homography {
                            matrix,
                            grid,
                            interpolation,
                        },
                        border,
                        refused,
                    });
                }
            }
        }
    }
    // Saturated coefficients, a denominator that crosses zero on a grid
    // point, what the op refuses.
    let ramp = g(-0.5, 0.0, 1.0, 1.0, 8, 1);
    let hard: Vec<([[f32; 3]; 3], GridSampler, bool)> = vec![
        (
            [[1.0e30, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            g(0.0, 0.0, 1.0, 1.0, 3, 2),
            false,
        ),
        (
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]],
            g(0.0, 0.0, 1.0, 1.0, 3, 2),
            true,
        ),
        (
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, -5.0]],
            ramp,
            true,
        ),
        (
            [[f32::NAN, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            g(0.0, 0.0, 1.0, 1.0, 3, 2),
            true,
        ),
        (
            [[1.0, 0.0, 0.0], [0.0, f32::INFINITY, 0.0], [0.0, 0.0, 1.0]],
            g(0.0, 0.0, 1.0, 1.0, 3, 2),
            true,
        ),
        (IDENTITY, g(f32::NAN, 0.0, 1.0, 1.0, 3, 2), true),
        (IDENTITY, g(0.0, f32::NEG_INFINITY, 1.0, 1.0, 3, 2), true),
        (IDENTITY, g(3.0e38, 0.0, 3.0e38, 1.0, 3, 2), true),
    ];
    // Crafted for the kernel's wide arithmetic (none refused):
    // - a negative numerator whose f64 quotient is an f32 tie that rounds
    //   up to -0.5 (column 1), so the nearest tap is -1, not 0;
    // - an x step whose product with column 3 carries between the u32
    //   limbs of the i128, numerator and denominator alike;
    // - a numerator above 2^64 whose f64 rounding needs its lowest bit,
    //   then an f32 rounding up to a coordinate one ulp above the one
    //   where the bilinear sample of (0, 3) changes.
    let carry_a = 5_600_012.0f32;
    let carry_b = 16_754_427.0f32;
    let crafted: Vec<([[f32; 3]; 3], GridSampler, BorderMode)> = vec![
        (
            [[1.0 / 1024.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            g(-512.0, 0.0, 1.0 / 65536.0, 0.0, 3, 1),
            Mirror,
        ),
        (
            [
                [carry_a / 65536.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [carry_a / 65536.0, 0.0, 1.0],
            ],
            g(-carry_b / 2.0, 0.0, carry_b, 0.0, 4, 1),
            Clamp,
        ),
        (
            [
                [1.0 / 65536.0, 256.0, 13_981_012.0 * 512.0],
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 8_589_934_592.0],
            ],
            g(2049.0 / 65536.0, 1.0, 0.0, 0.0, 2, 1),
            Clamp,
        ),
    ];
    for (matrix, grid, border) in crafted {
        for interpolation in [Nearest, Bilinear] {
            out.push(Job {
                op: Op::Homography {
                    matrix,
                    grid,
                    interpolation,
                },
                border,
                refused: false,
            });
        }
    }
    for (matrix, grid, refused) in hard {
        for interpolation in [Nearest, Bilinear] {
            out.push(Job {
                op: Op::Homography {
                    matrix,
                    grid,
                    interpolation,
                },
                border: Clamp,
                refused,
            });
        }
    }
    for (grid, interpolation) in [
        (g(0.0, 0.0, 1.0, 1.0, 0, 3), Bilinear),
        (g(0.0, 0.0, f32::NAN, 1.0, 2, 2), Nearest),
        (g(0.0, 0.0, 1.0, 1.0, 2, 2), Lanczos { lobes: 3 }),
    ] {
        out.push(Job {
            op: Op::Homography {
                matrix: IDENTITY,
                grid,
                interpolation,
            },
            border: Mirror,
            refused: true,
        });
    }
    if w * h >= LARGE_AREA {
        out.push(Job {
            op: Op::Homography {
                matrix: MATRICES[2],
                grid: large_grid(),
                interpolation: Bilinear,
            },
            border: Clamp,
            refused: false,
        });
    }
    out
}

fn p(x: f32, y: f32) -> RemapPoint {
    RemapPoint { x, y }
}

fn map_of(width: usize, height: usize, points: Vec<RemapPoint>) -> DenseRemapMap {
    DenseRemapMap::new(width, height, points).expect("a dense map")
}

fn remap_maps(w: usize, h: usize) -> Vec<(DenseRemapMap, &'static str)> {
    let mut seed = (w as u64) << 20 | h as u64 | 0xc5;
    let (cols, rows) = (w.min(9), h.min(6));
    let mut noisy = Vec::with_capacity(cols * rows);
    for _ in 0..cols * rows {
        let x = (xorshift(&mut seed) >> 40) as f32 / 16.0 - 2.5;
        let y = (xorshift(&mut seed) >> 40) as f32 / 16.0 - 2.5;
        noisy.push(p(x * w as f32 / 4.0, y * h as f32 / 4.0));
    }
    let single_row = (0..cols)
        .flat_map(|x| {
            [
                p(x as f32 * 1.25 - 0.5, 1.75),
                p(x as f32 * 0.5 + 0.25, 1.25),
            ]
        })
        .collect();
    let tiny = f32::from_bits(0x0000_0401);
    let negative_tiny = f32::from_bits(0x8000_0401);
    let identity = |width, height| {
        (0..height)
            .flat_map(|y| (0..width).map(move |x| p(x as f32, y as f32)))
            .collect()
    };
    let half = |width, height| {
        (0..height)
            .flat_map(|y| (0..width).map(move |x| p(x as f32 + 0.5, y as f32 + 0.5)))
            .collect()
    };
    vec![
        (map_of(cols, rows, noisy), "noise"),
        (map_of(w, h, identity(w, h)), "identity"),
        (
            map_of(w.div_ceil(2), h, identity(w.div_ceil(2), h)),
            "narrow",
        ),
        (map_of(w, h, half(w, h)), "half pixels"),
        (
            map_of(w + 3, 1, half(w + 3, 1)),
            "half pixels past the image",
        ),
        (map_of(cols, 2, single_row), "one source row"),
        (
            map_of(
                4,
                2,
                vec![
                    p(1.0e7, 0.5),
                    p(-3.0e9, 0.5),
                    p(2.0e9, 1.0e7),
                    p(0.5, 3.0e9),
                    p(-2.0e9, -3.0e9),
                    p(8_388_608.0, -8_388_608.0),
                    p(-0.0, -0.0),
                    p(w as f32 - 1.0, h as f32 - 1.0),
                ],
            ),
            "saturating",
        ),
        (
            map_of(
                4,
                1,
                vec![
                    p(tiny, negative_tiny),
                    p(negative_tiny, tiny),
                    p(-0.0, tiny),
                    p(0.0, negative_tiny),
                ],
            ),
            "subnormal",
        ),
        (
            // 7 and 14 at x 2 and 3: the top row's fused multiply-add
            // gives 7.5, a separately rounded product 7.4999995.
            map_of(1, 1, vec![p(2.0 + 1_198_372.0 / 16_777_216.0, 0.0)]),
            "fused top row",
        ),
        (map_of(2, 1, vec![p(f32::NAN, 0.5), p(0.5, 0.5)]), "nan x"),
        (
            map_of(2, 1, vec![p(0.5, 0.5), p(0.5, f32::INFINITY)]),
            "infinite y",
        ),
    ]
}

fn remap_refused(
    map: &DenseRemapMap,
    (w, h): (usize, usize),
    border: BorderMode,
    bilinear: bool,
) -> bool {
    map.points.iter().any(|point| {
        if !point.x.is_finite() || !point.y.is_finite() {
            return true;
        }
        if border != Skip {
            return false;
        }
        if bilinear {
            linear_outside(point.x, w) || linear_outside(point.y, h)
        } else {
            nearest_outside(point.x, w) || nearest_outside(point.y, h)
        }
    })
}

fn remap_jobs(w: usize, h: usize, bilinear: bool) -> Vec<Job> {
    let mut out = Vec::new();
    for (map, _) in remap_maps(w, h) {
        for border in BORDERS {
            let refused = remap_refused(&map, (w, h), border, bilinear);
            out.push(Job {
                op: if bilinear {
                    Op::Linear(map.clone())
                } else {
                    Op::Nearest(map.clone())
                },
                border,
                refused,
            });
        }
    }
    out
}

fn patch_jobs(w: usize, h: usize) -> Vec<Job> {
    let specs = [
        (0, 0, w, h),
        (1, 0, w.saturating_sub(1).max(1), h),
        (-2, -1, w + 4, h + 3),
        (w as i32 + 3, 1, 2, 2),
        (-1, -1, 1, 1),
        ((w / 2) as i32, (h / 2) as i32, 1, 1),
        (i32::MAX - 1, i32::MIN + 1, 3, 3),
        (i32::MIN, i32::MAX - 1, 2, 3),
    ];
    let mut out = Vec::new();
    for (ox, oy, pw, ph) in specs {
        for border in BORDERS {
            let refused = border == Skip
                && (0..ph).any(|yy| {
                    (0..pw).any(|xx| {
                        outside(ox.saturating_add(xx as i32), w)
                            || outside(oy.saturating_add(yy as i32), h)
                    })
                });
            out.push(Job {
                op: Op::Patch {
                    origin: PatchOrigin { x: ox, y: oy },
                    size: size(pw, ph),
                },
                border,
                refused,
            });
        }
    }
    for (pw, ph) in [(0, 2), (2, 0)] {
        out.push(Job {
            op: Op::Patch {
                origin: PatchOrigin { x: 0, y: 0 },
                size: size(pw, ph),
            },
            border: Clamp,
            refused: true,
        });
    }
    out
}

/// A job's CPU result; `direct` calls the free functions.
fn cpu_job(variant: &Variant, job: &Job, direct: bool, pad: usize) -> Vec<u8> {
    let frame = frame_for(variant, pad);
    let source = luma_source(&frame, LumaPolicy::PreferNative).expect("luma");
    let rows = source.rows().expect("rows");
    let extent = size(rows.width(), rows.len());
    let run =
        |len: usize, fill: &mut dyn FnMut(&mut [u8]) -> Result<(), eidos_core::EidosError>| {
            let mut dst = vec![0u8; len];
            fill(&mut dst).map(|()| dst)
        };
    let result = match &job.op {
        Op::Grid {
            grid,
            interpolation,
        } => run(grid.cells_x * grid.cells_y, &mut |dst| {
            if direct {
                sample_grid_luma_centers_into(job.border, rows, extent, *grid, *interpolation, dst)
            } else {
                LumaGridSampler::new().sample_centers(
                    job.border,
                    source,
                    *grid,
                    *interpolation,
                    dst,
                )
            }
        }),
        Op::Points(points) => run(points.len(), &mut |dst| {
            LumaGridSampler::new().sample_points_bilinear(job.border, source, points, dst)
        }),
        Op::Cells { mode, grid, cell } => run(grid.cells_x * grid.cells_y, &mut |dst| {
            sample_cell_grid_luma_into(*mode, job.border, rows, extent, *grid, *cell, dst)
        }),
        Op::Homography {
            matrix,
            grid,
            interpolation,
        } => run(grid.cells_x * grid.cells_y, &mut |dst| {
            sample_homography_grid_luma_centers_into(
                job.border,
                rows,
                extent,
                *matrix,
                *grid,
                *interpolation,
                dst,
            )
        }),
        Op::Nearest(map) => run(map.width * map.height, &mut |dst| {
            LumaRemapper::new().remap_nearest(job.border, source, map, dst)
        }),
        Op::Linear(map) => run(map.width * map.height, &mut |dst| {
            LumaRemapper::new().remap_bilinear(job.border, source, map, dst)
        }),
        Op::Patch { origin, size } => run(size.width * size.height, &mut |dst| {
            LumaPatchExtractor::new().fill(job.border, source, *origin, *size, dst)
        }),
    };
    assert_eq!(
        result.is_err(),
        job.refused,
        "the CPU must {}refuse this job of {} ({}x{})",
        if job.refused { "" } else { "not " },
        job.name(),
        variant.w,
        variant.h,
    );
    outcome(result)
}

impl Job {
    fn name(&self) -> String {
        let border = self.border;
        match &self.op {
            Op::Grid { grid, .. } => format!("grid {grid:?} {border:?}"),
            Op::Points(points) => format!("points {} {border:?}", points.len()),
            Op::Cells { mode, grid, cell } => {
                format!("cells {mode:?} {grid:?} {cell:?} {border:?}")
            }
            Op::Homography { matrix, grid, .. } => {
                format!("homography {matrix:?} {grid:?} {border:?}")
            }
            Op::Nearest(map) | Op::Linear(map) => {
                format!("remap {}x{} {border:?}", map.width, map.height)
            }
            Op::Patch { origin, size } => format!("patch {origin:?} {size:?} {border:?}"),
        }
    }
}

fn run_cpu(input: &Input, jobs_of: fn(usize, usize) -> Vec<Job>, direct: bool) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        let jobs = jobs_of(variant.w, variant.h);
        for job in cases(&variant, &jobs) {
            out.extend(both_routes(|pad| cpu_job(&variant, &job, direct, pad)));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn gpu_job(kernel: &mut GpuSampling, device: &Device, variant: &Variant, job: &Job) -> Vec<u8> {
    let src = luma_image(variant);
    let extent = size(variant.w, variant.h);
    let border = job.border;
    let result = match &job.op {
        Op::Grid {
            grid,
            interpolation,
        } => kernel.sample_centers(device, border, src, extent, *grid, *interpolation),
        Op::Points(points) => kernel.sample_points_bilinear(device, border, src, extent, points),
        Op::Cells { mode, grid, cell } => {
            kernel.sample_cells(device, *mode, border, src, extent, *grid, *cell)
        }
        Op::Homography {
            matrix,
            grid,
            interpolation,
        } => kernel.sample_homography_centers(
            device,
            border,
            src,
            extent,
            *matrix,
            *grid,
            *interpolation,
        ),
        Op::Nearest(map) => kernel.remap_nearest(device, border, src, extent, map),
        Op::Linear(map) => kernel.remap_bilinear(device, border, src, extent, map),
        Op::Patch { origin, size } => {
            kernel.extract_patch(device, border, src, extent, *origin, *size)
        }
    };
    outcome(result)
}

#[cfg(feature = "gpu")]
fn run_gpu(device: &Device, input: &Input, jobs_of: fn(usize, usize) -> Vec<Job>) -> Output {
    use std::cell::RefCell;
    thread_local! {
        static KERNEL: core::mem::ManuallyDrop<RefCell<Option<GpuSampling>>> =
            const { core::mem::ManuallyDrop::new(RefCell::new(None)) };
    }
    KERNEL.with(|slot| {
        let mut slot = slot.borrow_mut();
        let kernel =
            slot.get_or_insert_with(|| GpuSampling::new(device).expect("the sampling kernels"));
        let mut out = Vec::new();
        for variant in variants(input) {
            let jobs = jobs_of(variant.w, variant.h);
            for job in cases(&variant, &jobs) {
                out.extend(gpu_job(kernel, device, &variant, &job));
            }
        }
        Output::Bytes(out)
    })
}

macro_rules! sampling_case {
    ($jobs:expr, $direct:expr, $cpu:ident, $gpu:ident) => {
        pub(super) fn $cpu(input: &Input) -> Output {
            run_cpu(input, $jobs, $direct)
        }

        #[cfg(feature = "gpu")]
        pub(super) fn $gpu(device: &Device, input: &Input) -> Output {
            run_gpu(device, input, $jobs)
        }
    };
}

fn grid_and_point_jobs(w: usize, h: usize) -> Vec<Job> {
    let mut out = grid_jobs(w, h);
    out.extend(point_jobs(w, h));
    out
}

fn nearest_remap_jobs(w: usize, h: usize) -> Vec<Job> {
    remap_jobs(w, h, false)
}

fn linear_remap_jobs(w: usize, h: usize) -> Vec<Job> {
    remap_jobs(w, h, true)
}

sampling_case!(grid_and_point_jobs, false, sample_grid_cpu, sample_grid_gpu);
sampling_case!(
    grid_jobs,
    true,
    sample_grid_direct_cpu,
    sample_grid_direct_gpu
);
sampling_case!(cell_jobs, true, sample_cell_grid_cpu, sample_cell_grid_gpu);
sampling_case!(
    homography_jobs,
    true,
    sample_homography_grid_cpu,
    sample_homography_grid_gpu
);
sampling_case!(nearest_remap_jobs, true, sample_remap_cpu, sample_remap_gpu);
sampling_case!(
    linear_remap_jobs,
    true,
    sample_remap_linear_cpu,
    sample_remap_linear_gpu
);
sampling_case!(patch_jobs, true, extract_patch_cpu, extract_patch_gpu);
