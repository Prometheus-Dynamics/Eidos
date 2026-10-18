//! Synthetic frame fixtures for Eidos tests and benches.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`, so the
//! op crates' no_std host tests (`--no-default-features`) build their
//! fixtures without turning `std` back on for the crates under test.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

mod builder;
mod clock;
mod markers;
mod patterns;
mod storage;
mod types;
mod yuv;

pub use builder::*;
pub use clock::install_test_clock;
pub use storage::*;
pub use types::*;
pub use yuv::yuv_frame_with_luma;

#[cfg(test)]
mod tests;
