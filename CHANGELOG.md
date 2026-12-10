# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [5.0.0] - PENDING/TBD

### Goals

- [] implement a stable public API.
- [] support defmtt & rtt-target

### Changed

- __Breaking Change__: New public API.
- __Breaking Change__: `DeviceClockData.weekday` is now the exported `Weekday` enum, not a raw `u8`. `Weekday::from` is replaced by the fallible `TryFrom<u8>` and by `Weekday::from_sunday_zero_offset`.
- __Breaking Change__: `DeviceError` is now `Bus | InvalidValue | TimeInvalid`. `ClockRead(String)` is removed, and the crate no longer needs `alloc`.
- `set_datetime` follows the manual's RESET procedure and writes the time in a single I2C transaction.
- `read_now` reads the time in a single I2C transaction, re-reads at :59 to avoid torn readings, and masks the unused bits.

### Added

- `read_now` returns `DeviceError::TimeInvalid` while the chip's V2F flag is set, i.e. after power-on or a voltage drop. `set_datetime` clears V1F/V2F.
- `set_datetime` returns `DeviceError::InvalidValue` for out-of-range fields, without touching the bus.
- `DeviceError` implements `Display` and `core::error::Error`.

- __Breaking Change__: years are limited to 2000-2099, the range the chip's leap-year logic supports. `CurrentYear::new` (which panicked before 1970 and mapped 1970 and 2070 to the same value) is replaced by `CurrentYear::try_from(u16)`. The `Year` enum and `ReadingFormatter::set_century`/`century` are removed; readings always print as 20xx.
- `DateTimeBuilder::new()` (and `Default`) start at 2000-01-01, a Saturday, not 1970-01-01.
- `Weekday`, `Month`, `CurrentYear` and `DateTimeBuilder` are exported from the crate root.
- `DeviceClockData::full_year()` and `CurrentYear::full()` return the four-digit year.

### Fixed

- `DateTimeBuilder::build` dropped the weekday.
- A 1970 date written through the builder read back as 2070.

## [4.0.0] - 06 October 2024

### Changed

- __Breaking Change__: New public API.

This release has been tested on:

- Raspberry Pi Pico (RP2040)
- RAKwireless RAK3172 (STM32wle5cc)

## [3.0.0] - 15 Sept 2024 - Yanked

### Changed

- __Breaking Change__: Underlying driver is protected from the public API.

## [2.0.0] - 14 Sept 2024 - Yanked

### Changed

- __Breaking Change__: `RTClock::new()` accepts a shared reference to the shared bus; this allows communicating with
  multiple rtc chips at different addresses.

## [1.0.0] - 14 Sept 2024 - Yanked

### Changed

- __Breaking Change__: Removed alloc as a default requirement
- __Breaking Change__: Brand new public API via `RTCClock`, refer to docs for details.
- Tested (compilation/clippy) with Embassy and `defmt`.
- TODO: Testing on actual hardware.

## [0.4.4] - 1 March 2024 - Yanked

### Changed

- __Breaking Change__: Fully revised module organisation
- __Breaking Change__: Revised error API
- Renamed `Rv8803<_>::from_i2c0` to `Rv8803<_>::from_i2c`.

## [0.1.0] - 1 January 2022 - Yanked

- Initial release


