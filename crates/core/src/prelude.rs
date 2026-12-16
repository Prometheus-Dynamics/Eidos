//! What every Eidos module needs from `alloc` and the float shim, so a
//! crate builds the same with and without `std`: `use eidos_core::prelude::*;`
//! at the top of a module.
//!
//! With `std` these are the very items std's prelude names (`alloc`'s), so
//! nothing changes; without `std` they fill the gap `core`'s prelude leaves.
//! [`Float`](crate::math::Float) comes in unnamed for `x.sqrt()` and the
//! other float methods `core` lacks; where std is linked its inherent
//! methods win, so std builds call exactly what they called before.

pub use crate::frame_compat::FrameLeaseCompat as _;
pub use crate::math::Float as _;
pub use alloc::borrow::ToOwned;
pub use alloc::boxed::Box;
pub use alloc::format;
pub use alloc::string::{String, ToString};
pub use alloc::vec;
pub use alloc::vec::Vec;
