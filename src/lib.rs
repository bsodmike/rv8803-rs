//! no_std embedded-hal driver for the `rv8803` RTC clock chip.

#![no_std]
#![forbid(unsafe_code)]
#![deny(dead_code, unused_imports, clippy::unwrap_used)]
// #![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg), feature(doc_auto_cfg))]

mod error;
#[allow(dead_code)]
mod formatter;
mod internal;
mod log;
mod models;

use internal::Driver;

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
    chip::{Config, Device, DeviceError, I2cAddressing, I2cInterface},
    log::ReadingFormatter,
    models::{CurrentYear, DateTimeBuilder, DeviceClockData, Month, Weekday},
};

/// Re-exports
pub mod prelude {}
