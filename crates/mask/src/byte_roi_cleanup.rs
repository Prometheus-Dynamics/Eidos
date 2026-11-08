#[allow(unused_imports)]
use eidos_core::prelude::*;

pub trait ByteMaskRoiBounds {
    fn x0(&self) -> usize;
    fn y0(&self) -> usize;
    fn x1(&self) -> usize;
    fn y1(&self) -> usize;
}

pub type ByteMaskRoi = eidos_geometry::HalfOpenBoxU;

impl ByteMaskRoiBounds for eidos_geometry::HalfOpenBoxU {
    fn x0(&self) -> usize {
        self.x0
    }

    fn y0(&self) -> usize {
        self.y0
    }

    fn x1(&self) -> usize {
        self.x1
    }

    fn y1(&self) -> usize {
        self.y1
    }
}

#[cfg(test)]
mod tests {}
