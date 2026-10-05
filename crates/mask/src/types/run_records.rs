use crate::bitmask_runs::LabeledRunSpanEntry;
use crate::fast_cell_grid::BinaryRunEntry;
use crate::run_interval_merge::{MergeableLabeledRunSpan, RunInterval};
use crate::run_label::{
    ComponentRowRunEntry, ComponentRunSpanEntry, ComponentRunSpanFromEntry,
    ComponentRunSpanMutEntry,
};

use super::components::ComponentRunSpan;
use super::runs::BinaryRun;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentRowRunRecord {
    pub x0: u16,
    pub x1: u16,
    pub label: u32,
}

impl ComponentRowRunEntry for ComponentRowRunRecord {
    fn new_component_row_run(x0: usize, x1: usize, label: usize) -> Self {
        Self {
            x0: x0 as u16,
            x1: x1 as u16,
            label: label as u32,
        }
    }

    fn row_x0(self) -> usize {
        self.x0 as usize
    }

    fn row_x1(self) -> usize {
        self.x1 as usize
    }

    fn row_label(self) -> usize {
        self.label as usize
    }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentRunRecord {
    pub label: u16,
    pub y: u16,
    pub x0: u16,
    pub x1: u16,
}

impl LabeledRunSpanEntry for ComponentRunRecord {
    fn new_labeled_run(y: usize, x0: usize, x1: usize, label: usize) -> Self {
        Self {
            y: y as u16,
            x0: x0 as u16,
            x1: x1 as u16,
            label: label as u16,
        }
    }
}

impl MergeableLabeledRunSpan for ComponentRunRecord {
    fn new_labeled_run(y: usize, x0: usize, x1: usize, label: usize) -> Self {
        Self {
            y: y as u16,
            x0: x0 as u16,
            x1: x1 as u16,
            label: label as u16,
        }
    }

    fn interval(self) -> RunInterval {
        RunInterval {
            y: self.y as usize,
            x0: self.x0 as usize,
            x1: self.x1 as usize,
        }
    }

    fn set_x1(&mut self, x1: usize) {
        self.x1 = x1 as u16;
    }
}

impl ComponentRunSpanEntry for ComponentRunRecord {
    fn component_y(self) -> usize {
        self.y as usize
    }

    fn component_x0(self) -> usize {
        self.x0 as usize
    }

    fn component_x1(self) -> usize {
        self.x1 as usize
    }

    fn component_label(self) -> usize {
        self.label as usize
    }
}

impl ComponentRunSpanMutEntry for ComponentRunRecord {
    fn set_component_label(&mut self, label: usize) {
        self.label = label as u16;
    }
}

impl ComponentRunSpanFromEntry for ComponentRunRecord {
    fn from_component_run_span(run: ComponentRunSpan) -> Self {
        Self {
            y: run.y as u16,
            x0: run.start_x as u16,
            x1: run.end_x as u16,
            label: run.label as u16,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackedComponentRun {
    pub y: u16,
    pub x0: u16,
    pub x1: u16,
    pub label: u32,
}

impl ComponentRunSpanEntry for PackedComponentRun {
    fn component_y(self) -> usize {
        self.y as usize
    }

    fn component_x0(self) -> usize {
        self.x0 as usize
    }

    fn component_x1(self) -> usize {
        self.x1 as usize
    }

    fn component_label(self) -> usize {
        self.label as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BinaryTraceRun {
    pub y: u32,
    pub x0: u32,
    pub x1: u32,
}

impl BinaryRunEntry for BinaryTraceRun {
    fn from_binary_run(run: BinaryRun) -> Self {
        Self {
            y: run.y,
            x0: run.start_x,
            x1: run.end_x,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_run_record_covers_labeling_traits() {
        let mut run =
            <ComponentRunRecord as MergeableLabeledRunSpan>::new_labeled_run(3, 10, 18, 7);

        assert_eq!(
            run.interval(),
            RunInterval {
                y: 3,
                x0: 10,
                x1: 18,
            }
        );
        assert_eq!(run.component_y(), 3);
        assert_eq!(run.component_x0(), 10);
        assert_eq!(run.component_x1(), 18);
        assert_eq!(run.component_label(), 7);

        run.set_x1(22);
        run.set_component_label(9);

        assert_eq!(run.x1, 22);
        let label = run.label;
        assert_eq!(label, 9);
        assert_eq!(core::mem::size_of::<ComponentRunRecord>(), 8);
    }

    #[test]
    fn row_and_binary_records_keep_source_coordinates() {
        let row = ComponentRowRunRecord::new_component_row_run(4, 12, 5);
        assert_eq!((row.row_x0(), row.row_x1(), row.row_label()), (4, 12, 5));

        let binary = BinaryTraceRun::from_binary_run(BinaryRun {
            y: 6,
            start_x: 8,
            end_x: 17,
        });
        assert_eq!((binary.y, binary.x0, binary.x1), (6, 8, 17));
    }
}
