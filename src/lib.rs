//! no_std embedded-hal driver for the `rv8803` RTC clock chip.

#![no_std]
#![forbid(unsafe_code)]
// #![deny(dead_code, unused_imports, clippy::unwrap_used)]
#![cfg_attr(docsrs, feature(doc_cfg), feature(doc_auto_cfg))]
// #![deny(missing_docs)]
// #![deny(dead_code, unused_imports)]

extern crate alloc;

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
};
pub use models::DeviceClockData;

/// Re-exports
pub mod prelude {}
