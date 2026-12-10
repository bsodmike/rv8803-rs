# Triage: rv8803-rs and NTP integration

Date: 2026-12-10

Sources:

- A review of the whole `rv8803-rs` codebase.
- Local `cargo check` of each feature combination, plus `cargo test`.
- A docs build with `--cfg docsrs` on `rustc 1.102.0-nightly`.
- The `ntp_result.png` log capture.
- `esp32-poc-01/firmware-003-esp32/src/tasks/external_rtc.rs`, where the firmware uses this crate.

Priority key:

- **P0**: CI is broken, or wrong data reaches the chip.
- **P1**: Wrong or misleading behaviour.
- **P2**: API or docs debt.
- **P3**: Hygiene.

Each item has a status. **Confirmed** means it was reproduced with the compiler or read directly in the code. **Suspected** means it needs checking against hardware or the datasheet.

A note on the register map: the addresses in `src/internal/registers.rs` (Hundredths 0x10 through Year 0x17, and Extension/Flag/Control at 0x1D-0x1F) use the RV-8803 extended register block. They are correct, and this list raises no issue with them.

---

## P0: CI is broken

### 1. The CI `build` job fails under `-D warnings`. Confirmed.

The default features produce 7 warnings. Every other feature combination also warns.

- `log_info!`, `log_warn!` and `log_error!` are never used (`src/macros.rs:12,19,26`).
- `CurrentYear` and `DateTimeBuilder` are never constructed, because they are private and unused.
- `linux-embedded-hal` is an unused dependency.

Fix one of two ways: use the macros or remove them, and export or remove the dead types (see item 15).

### 2. The `doc` job and docs.rs build fail. Confirmed.

`src/lib.rs:6` enables `feature(doc_auto_cfg)`. Current nightly rejects that with `E0557: feature has been removed`. Fix: keep only `feature(doc_cfg)`.

### 3. `linux-embedded-hal` is a normal dependency on Linux. Fixed in `4cc3ca1`, as a dev-dependency (version bumped to 0.5, `i2c` feature only).

`Cargo.toml:27-28` puts it under `[target.'cfg(target_os = "linux")'.dependencies]`. Every Linux user of this `no_std` library therefore pulls in a std HAL that the library never uses. Only `examples/basic.rs:22` uses it (`I2cdev`), and examples can use dev-dependencies. The example needs only the crate's `i2c` feature, but the defaults also enable `gpio_cdev`, `gpio_sysfs` and `spi`. Fix, tested on a copy (the lib warning goes away and the example still builds):

```toml
[target.'cfg(target_os = "linux")'.dev-dependencies]
linux-embedded-hal = { version = "0.4", default-features = false, features = ["i2c"] }
```

---

## P0: Wrong data reaches the chip

### 4. The firmware writes the weekday in the wrong encoding. Fixed in the esp32-poc-01 working tree (2026-12-10); not yet committed or tested on hardware.

`external_rtc.rs:52` sets `weekday: datetime.weekday().to_sunday_zero_offset() as u8`, which gives 0-6. The RV-8803 stores the weekday as a single bit per day, with exactly one bit set (Sunday=1, Monday=2, ..., Saturday=64).

- Wednesday becomes 3 (`0b11`, Sunday and Monday together).
- Sunday becomes 0 (no bit set).

Fix applied: `weekday: 1u8 << datetime.weekday().to_sunday_zero_offset()`, with a comment explaining that each day is a single bit. The shift was checked on the host for all seven days. The root cause in the driver (item 8) is still open.

### 5. `DateTimeBuilder::build` drops the weekday. Confirmed.

`src/models.rs:445-453` builds the result with `..Default::default()` and never uses `self.weekday`. The output weekday is always 0, which is invalid on the chip.

### 6. `set_datetime` never sets RESET before writing. Suspected; check the datasheet procedure.

`src/internal/update.rs:38-43` only clears Control bit 0 after the writes. If RESET was not already set, clearing it does nothing. The expected sequence is:

1. Set RESET.
2. Write the time registers.
3. Clear RESET.

That sequence keeps the sub-second divider aligned with the new time.

### 7. Hundredths is never written. Confirmed.

`set_datetime` skips register 0x10. The firmware computes hundredths from `seconds_fraction` (`external_rtc.rs:48`; the capture gives 90), and the driver discards it. Writing 0x10 needs the RESET sequence in item 6. Decide whether hundredths are settable at all; if they are not, document that.

### 8. The driver uses a raw `u8` for the weekday. Confirmed.

`DeviceClockData.weekday` is a raw `u8` with no type and no documentation.

- `now()` returns the raw weekday byte, a single bit per day (`src/internal/now.rs:37`).
- `set_datetime` writes it unchecked (`src/internal/update.rs:35`).
- `Weekday::from` maps any invalid value to Sunday (`src/models.rs:213`), so bad data is hidden.

Fix options:

- Use the `Weekday` enum in `DeviceClockData`.
- Or, at minimum, validate that exactly one bit is set and document the single-bit encoding.

### 9. No validation on write. Confirmed.

`dec_to_bcd` (`src/models.rs:466`) gives a wrong BCD for 100-159 and overflows at 160 or more, which panics in debug builds. No ranges are checked: hours 0-23, minutes and seconds 0-59, date 1-31, month 1-12, year 0-99. Return an error variant instead.

---

## P1: Correctness and robustness

### 10. Reads and writes are not atomic. Confirmed.

`now()` makes 8 separate I2C transactions and `set_datetime` makes 7. A rollover between transactions can give a torn time, for example 12:59:59 read as 13:59:59. Use one burst `write_read` from 0x10 for 8 bytes, and one burst write.

### 11. No check that the stored time is valid. Confirmed.

The driver never reads the Flag register (0x1E) for V1F/V2F, the voltage-low flags. An unset chip, or one that lost backup power, is reported as a real time.

The capture shows `00:07:07, Saturday, 00 January 2000`, which is an unset chip. Options:

- Expose the flag state.
- Return an error such as `DeviceError::TimeInvalid`.
- Clear the flags in `set_datetime`.

### 12. A date of `00` was read from the chip. Suspected.

The date register range is 1-31. Compare the observed value with the power-on reset table in the RV-8803 application manual.

- If the manual says the reset value is `01`, something is writing or misreading 0x15. That capture was taken before commit `4056469`, which moved the RTC to i2c0, so re-test on the current build.
- If the manual allows `00`, then this is just the reset state, and item 11 covers it.

### 13. Year and century handling is inconsistent. Confirmed.

- The chip stores a 2-digit year (00-99). The "2000" in the capture comes from `ReadingFormatter`'s default `Year::TwentyFirstCentury` (`src/models.rs:362-363`), not from the chip.
- `DateTimeBuilder::new()` defaults to 1970-01-01, Thursday (`src/models.rs:388-390`). Written to the chip, that reads back as **2070**.
- `CurrentYear::new` maps 1970 and 2070 to the same byte. It panics below 1970 (`src/models.rs:110-112`) and silently truncates from 2256. Its panic message says "greater than 1970", but 1970 itself is accepted.
- The `u8` payload of `Year` (for example `TwentyFirstCentury(20)`) is ignored by `pad_year`.

Decide on a supported range, for example 2000-2099. Default to 2000-01-01, Saturday, which is the chip's natural zero. Then drop or correct the 1970 path.

### 14. The firmware sets the RTC with a stale SNTP result. Confirmed, in the firmware.

The SNTP result goes through a channel, and `external_rtc_task` only reads it after its own 10 s sleep (`external_rtc.rs:21,41`). The time written can therefore be up to about 10 s old.

By comparison, the capture shows an NTP offset of -0.73 s, a 54 ms round trip and a root dispersion of about 1 ms, so this delay dominates the error. Two possible fixes:

- Write the RTC as soon as the result arrives (await the channel).
- Or add the time elapsed since the reply was received.

Also, `set_datetime(...).expect(...)` (`external_rtc.rs:60`) panics the task on any bus error.

### 15. Several types users need are unreachable. Confirmed.

`Weekday`, `Month`, `Year`, `CurrentYear` and `DateTimeBuilder` are `pub`, but they sit in the private `mod models` and are not re-exported. As a result:

- Users cannot call `ReadingFormatter::set_century`, because it takes a `Year`.
- Users cannot build a datetime with the builder.

`pub mod prelude {}` (`src/lib.rs:41`) is empty. Re-export these types, or remove them.

### 16. `read_now` and `set_datetime` only work with 7-bit addresses. Confirmed.

They are bound to `SevenBitAddress` (`src/chip.rs:100,117`). Devices built with `new_i2c_10bit` and `new_i2c_with_address::<TenBitAddress>` can only call `chip_id`. Either make the bound generic over the mode, or drop 10-bit support, since the RV-8803 is 7-bit only at 0x32.

### 17. `chip_id` is a public placeholder. Confirmed.

`src/chip.rs:126` reads 0x0F, which is the Control register in the basic block, not a chip ID. Remove it, as PRD-01 already asks. The example and the test depend on it.

---

## P2: API and docs debt

### 18. Error types are unfinished. Confirmed.

- `DeviceError` has no `Display` or `core::error::Error` impl.
- `DeviceError::ClockRead(String)` (`src/chip.rs:13`) is never constructed, yet it is the only reason for `extern crate alloc` (`src/lib.rs:10`). CHANGELOG 1.0.0 claims alloc was removed.
- `error::Error` is dead code.

Replace `ClockRead(String)` with variants that need no allocation, such as `InvalidValue` and `TimeInvalid`.

### 19. `Register::ControlReset = 0` is a bit index inside the register enum. Confirmed.

`src/internal/registers.rs:32` stores a bit number in an enum of register addresses. Move it to a `const CONTROL_RESET_BIT: u8 = 0`. Also, `write_bit` always returns `Ok(true)`.

### 20. The README examples do not compile. Confirmed.

They use `rv8803::ClockData`, `.now()`, `.update()`, `prelude::LoggableClockData`, `prelude::DriverError` and `Driver::new(i2c)`, none of which exist now. Rewrite them against `Device::read_now`, `set_datetime` and `ReadingFormatter`, and consider making them doc-tests.

### 21. `examples/basic.rs` only shows `chip_id`. Confirmed.

It never calls `read_now`, `set_datetime` or `ReadingFormatter`.

### 22. The PRDs have drifted from the code. Confirmed.

- PRD-01's acceptance list is entirely unchecked, and it still names `Chip`, `ChipConfig`, `PublicError`, `now` and `rtc_now`.
- PRD-02's test plan and atomic-update requirement are not implemented.
- PRD-03 "progress" has no progress tracking in it.

Update all three to match `Device`, `Config`, `DeviceError`, `read_now` and `set_datetime`.

### 23. The CHANGELOG 5.0.0 entry is empty. Confirmed.

It is missing:

- the renames: `Chip` to `Device`, and `PublicError`/`DriverError` to `DeviceError`
- the `rtt-target` feature
- the switch to defmt
- 10-bit addressing
- `ReadingFormatter`

It also has a typo ("defmtt"), and its checkboxes are written `- []` instead of `- [ ]`.

### 24. Test coverage is minimal. Confirmed.

There are 2 tests: `reads_chip_id` and `satisfies_partialeq`. Add mock-I2C tests for:

- BCD encode and decode, including out-of-range input
- `now()` against known register bytes
- the `set_datetime` write sequence
- weekday encoding
- bus-error propagation
- `ReadingFormatter` output

---

## P3: Tooling and hygiene

### 25. CI covers only the default features. Confirmed.

CI never runs `--no-default-features`, `--features rtt-target` or `--all-features`, yet the publish job uses `--all-features`. Add a feature matrix, or run `cargo hack --each-feature`.

### 26. The `log_*` macro sets differ by feature combination. Confirmed.

`log_warn!` and `log_error!` exist only with defmt alone. The `defmt` plus `rtt-target` variant passes defmt-style arguments to `format_args!`, which breaks on defmt format hints such as `{=u8}`.

### 27. No `rust-version` is declared. Suspected impact on the CI `msrv` job.

`Cargo.toml` has no `rust-version`. Meanwhile, `rust-toolchain.toml` pins an undated `nightly`, and the README says "tested against rust stable". Edition 2024 needs at least 1.85.

### 28. Smaller items. Confirmed.

- `dependabot.yml` watches `npm`, but the repo has no `package.json`.
- `typos` and `rust-toolchain` actions in CI are pinned to `@master`.
- The commented-out `#![deny(...)]` lines and the blanket `#[allow(dead_code)]` hide the problems in item 1.
- The default address 0x32 is duplicated (`src/chip.rs:46` and `src/internal/address.rs:3`).
- `DeviceClockData::from_datetime` takes an unusual argument order.

---

## Suggested order

1. Items 1-3, to get CI green.
2. Items 4, 5, 8 and 9: weekday encoding and validation.
3. Items 6, 7 and 10: an atomic write with the RESET sequence, using a burst read and a burst write.
4. Items 11-13: time validity and year handling.
5. Item 14, a firmware change.
6. Items 15-24: API and docs.
7. Items 25-28: tooling and hygiene.
