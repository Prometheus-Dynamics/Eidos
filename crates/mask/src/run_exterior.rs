use crate::{ComponentRunSpan, EidosResult};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug)]
pub struct ComponentRunExteriorMarkArgs<'a> {
    pub runs: &'a [ComponentRunSpan],
    pub row_offsets: &'a [usize],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunExteriorMarkConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunExteriorMarkReport {
    pub external_runs: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunExteriorMarkScratch {
    pub active: Vec<u8>,
    pub stack: Vec<usize>,
}

pub struct ComponentRunExteriorMarker {
    config: ComponentRunExteriorMarkConfig,
}

impl ComponentRunExteriorMarker {
    pub fn new(config: ComponentRunExteriorMarkConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunExteriorMarkConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunExteriorMarkArgs<'_>,
        scratch: &mut ComponentRunExteriorMarkScratch,
    ) -> EidosResult<ComponentRunExteriorMarkReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run exterior dimensions exceed run coordinates",
            });
        }
        if args.row_offsets.len() < args.height.saturating_add(1) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run exterior row offsets are smaller than dimensions",
            });
        }

        let run_count = args.runs.len();
        scratch.active.resize(run_count, 0);
        scratch.active[..run_count].fill(0);
        scratch.stack.clear();

        for y in 0..args.height {
            let row_start = args.row_offsets[y].min(run_count);
            let row_end = args.row_offsets[y + 1].min(run_count);
            if row_start > row_end {
                continue;
            }
            for run_index in row_start..row_end {
                let run = args.runs[run_index];
                let run_y = run.y as usize;
                let x0 = run.start_x as usize;
                let x1 = run.end_x as usize;
                if run_y == 0
                    || run_y.saturating_add(1) == args.height
                    || x0 == 0
                    || x1 == args.width
                {
                    mark_external_run(run_index, scratch);
                }
            }
        }

        while let Some(run_index) = scratch.stack.pop() {
            let run = args.runs[run_index];
            let y = run.y as usize;
            if y > 0 {
                mark_overlapping_runs(y - 1, run.start_x, run.end_x, args, scratch);
            }
            if y + 1 < args.height {
                mark_overlapping_runs(y + 1, run.start_x, run.end_x, args, scratch);
            }
        }

        Ok(ComponentRunExteriorMarkReport {
            external_runs: scratch
                .active
                .iter()
                .map(|value| usize::from(*value != 0))
                .sum(),
        })
    }
}

impl Default for ComponentRunExteriorMarker {
    fn default() -> Self {
        Self::new(ComponentRunExteriorMarkConfig)
    }
}

#[inline(always)]
fn mark_external_run(run_index: usize, scratch: &mut ComponentRunExteriorMarkScratch) {
    if scratch.active[run_index] == 0 {
        scratch.active[run_index] = 1;
        scratch.stack.push(run_index);
    }
}

fn mark_overlapping_runs(
    y: usize,
    x0: u32,
    x1: u32,
    args: ComponentRunExteriorMarkArgs<'_>,
    scratch: &mut ComponentRunExteriorMarkScratch,
) {
    let run_count = args.runs.len();
    let row_start = args.row_offsets[y].min(run_count);
    let row_end = args.row_offsets[y + 1].min(run_count);
    if row_start > row_end {
        return;
    }

    let mut lo = row_start;
    let mut hi = row_end;
    while lo < hi {
        let mid = (lo + hi) / 2;
        if args.runs[mid].end_x < x0 {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }

    let mut index = lo;
    while index < row_end {
        let run = args.runs[index];
        if run.start_x > x1 {
            break;
        }
        if run.end_x >= x0 && x1 >= run.start_x {
            mark_external_run(index, scratch);
        }
        index += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_border_connected_runs_and_leaves_enclosed_runs() {
        let runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 2,
                end_x: 4,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 3,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 7,
                end_x: 8,
                label: 0,
            },
        ];
        let row_offsets = vec![0, 1, 2, 3, 3];
        let mut scratch = ComponentRunExteriorMarkScratch::default();

        let report = ComponentRunExteriorMarker::default()
            .apply(
                ComponentRunExteriorMarkArgs {
                    runs: &runs,
                    row_offsets: &row_offsets,
                    width: 10,
                    height: 4,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.external_runs, 2);
        assert_eq!(&scratch.active, &[1, 1, 0]);
    }

    #[test]
    fn marks_runs_touching_vertical_frame_edges() {
        let runs = vec![
            ComponentRunSpan {
                y: 1,
                start_x: 0,
                end_x: 1,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 3,
                end_x: 6,
                label: 0,
            },
        ];
        let row_offsets = vec![0, 0, 2, 2];
        let mut scratch = ComponentRunExteriorMarkScratch::default();

        let report = ComponentRunExteriorMarker::default()
            .apply(
                ComponentRunExteriorMarkArgs {
                    runs: &runs,
                    row_offsets: &row_offsets,
                    width: 6,
                    height: 3,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.external_runs, 2);
        assert_eq!(&scratch.active, &[1, 1]);
    }
}
