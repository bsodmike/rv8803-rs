#![no_std]
#![forbid(unsafe_code)]
// #![deny(missing_docs, dead_code, clippy::unwrap_used)]
#![cfg_attr(docsrs, feature(doc_cfg), feature(doc_auto_cfg))]
// #![deny(unused_imports)]

extern crate alloc;

pub use crate::internal::Driver;
pub use crate::models::ClockData;

mod error;
#[allow(dead_code)]
mod formatter;
mod internal;
mod log;
mod models;

#[cfg(feature = "defmt")]
#[doc(hidden)]
pub use defmt as __defmt;

#[cfg(feature = "rtt-target")]
#[doc(hidden)]
pub use rtt_target as __rtt_target;

#[macro_use]
mod macros;

/// Public API for the `rv8803` chip over I2C.
mod chip;

pub mod prelude {
    pub use super::chip::{Chip, ChipConfig, DeviceError, I2cInterface};
}
