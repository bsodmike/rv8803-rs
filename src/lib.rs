#![no_std]
#![forbid(unsafe_code)]
// #![deny(missing_docs, dead_code, clippy::unwrap_used)]
#![cfg_attr(docsrs, feature(doc_cfg), feature(doc_auto_cfg))]
// #![deny(unused_imports)]

extern crate alloc;

mod error;
#[allow(dead_code)]
mod formatter;
mod internal;
mod log;
mod models;

use internal::Driver;
use models::ClockData;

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
pub use crate::{
    chip::{Chip, ChipConfig, DeviceError, I2cAddressing, I2cInterface},
    log::ChipReadingFormatter,
};

/// Re-exports
pub mod prelude {}
