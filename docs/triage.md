# Triage

Open issues not yet tracked in a PRD or ADR. The learnings and open items from the 2026-12-10 review are in `docs/adrs/2026-12-10.adr-driver-review-learnings.md`.

## 1. README is out of date (v4 API)

The crate is at `5.0.0`, but `README.md` still documents the 4.x API. Its examples do not compile against the current crate.

What is stale:

- **Types and methods that no longer exist:**
  - `Driver::new(i2c)`: `Driver` is internal now, and devices are built with `Device::new_i2c` / `Device::new`.
  - `rv8803::ClockData`: now `DeviceClockData`.
  - `rv8803.now(..)` / `rv8803.update(..)`: now `Device::read_now()` / `Device::set_datetime(&data)`.
  - `rv8803::prelude::LoggableClockData`: now `ReadingFormatter`.
  - `rv8803::prelude::DriverError::I2c`: now `DeviceError::{Bus, InvalidValue, TimeInvalid}`.
  - `prelude` is empty.
- **`CurrentYear::new(2024)`:** now `CurrentYear::try_from(2024)`, which accepts 2000-2099 only.
- **Behaviour the README does not mention:**
  - `read_now` returns `DeviceError::TimeInvalid` until the time has been set after power-on.
  - `DeviceClockData.weekday` is the `Weekday` enum.
  - `hundredths` is read-only.
- **Feature flags:** `defmt` (default) and `rtt-target` are not documented.
- **MSRV:** the README says it is "tested against rust `stable`". However, `rust-toolchain.toml` pins nightly, and `Cargo.toml` has no `rust-version` (edition 2024 needs at least 1.85).
- **`./build.sh` hint:** the README says a docs link is printed at the end; the script only runs `cargo doc`.

Suggested fix:

1. Rewrite both examples (blocking and async) against `Device`, `DateTimeBuilder`, `read_now`, `set_datetime` and `ReadingFormatter`, and handle `TimeInvalid`.
2. Make the main example a doc-test (or `include_str!` the README into `lib.rs` docs), so CI catches drift.
3. Document the feature flags, the 2000-2099 year range, and the MSRV once it is declared.
