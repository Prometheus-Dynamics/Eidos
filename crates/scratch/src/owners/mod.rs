#[allow(unused_imports)]
use crate::prelude::*;
use crate::{BorrowedScratch, OperationScratch, Scratch};

impl OperationScratch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn scratch(&self) -> &Scratch {
        &self.scratch
    }

    pub fn scratch_mut(&mut self) -> &mut Scratch {
        &mut self.scratch
    }
}

impl<'a> BorrowedScratch<'a> {
    pub fn new(scratch: &'a mut Scratch) -> Self {
        Self { scratch }
    }

    pub fn scratch_mut(&mut self) -> &mut Scratch {
        self.scratch
    }
}
