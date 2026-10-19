//! The dense and block-sparse linear algebra the solver needs, written for
//! it: small fixed-size Cholesky factors, and a block-sparse Cholesky with a
//! fill-reducing ordering.

pub(crate) mod block;
pub(crate) mod kernels;
pub(crate) mod small;

pub use block::Ordering;
