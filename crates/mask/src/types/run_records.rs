use crate::run_label::ComponentRunSpanEntry;

#[repr(C, packed(2))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentRunRecord {
    pub label: u16,
    pub y: u16,
    pub x0: u16,
    pub x1: u16,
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

#[cfg(test)]
mod tests {}
