# Triage: rv8803-rs and NTP integration

Date: 2026-12-10

Sources:

- A review of the whole `rv8803-rs` codebase.
- Local `cargo check` of each feature combination, plus `cargo test`.
- A docs build with `--cfg docsrs` on `rustc 1.102.0-nightly`.
- The `ntp_result.png` log capture.
- `esp32-poc-01/firmware-003-esp32/src/tasks/external_rtc.rs`, where the firmware uses this crate.
- `datasheets/RV-8803-C7_App-Manual.pdf` (Rev. 1.7, September 2026), cited below as "manual p.N".

Priority key:

- **P0**: CI is broken, or wrong data reaches the chip.
- **P1**: Wrong or misleading behaviour.
- **P2**: API or docs debt.
- **P3**: Hygiene.

Each item has a status. **Confirmed** means it was reproduced with the compiler, read directly in the code, or checked against the manual. **Suspected** means it needs checking against hardware. **Resolved** means the manual showed it is not a bug.

A note on the register map: the addresses in `src/internal/registers.rs` (Hundredths 0x10 through Year 0x17, and Extension/Flag/Control at 0x1D-0x1F) use the RV-8803 extended register block. They match the manual (p.10-11), and this list raises no issue with them. Values written in the basic block (00h-0Fh) and the extended block (10h-1Fh) mirror each other automatically.

---

## P0: CI is broken

### 1. The CI `build` job fails under `-D warnings`. Fixed: dead code exported (item 15) and the unused `log_*` macros allowed in `src/macros.rs`. Every feature combination now builds under `-D warnings`. The CI clippy job (`cargo clippy -- -D warnings`) still fails on two older lints: `needless_as_bytes` (`src/formatter.rs:51`) and `let_and_return` (`src/models.rs:464`).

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

The manual (p.13) says only that bit 0 is weekday 1 through bit 6 is weekday 7, each "assigned by the user", and "do not set 1 to more than one bit". Sunday = bit 0 is a convention, shared by this crate's `Weekday` enum, the Linux driver and SparkFun's. The day counter just rotates the bit at midnight, so any mapping works as long as reads and writes use the same one.

### 5. `DateTimeBuilder::build` drops the weekday. Fixed (PRD-04).

`src/models.rs:445-453` builds the result with `..Default::default()` and never uses `self.weekday`. The output weekday is always 0, which is invalid on the chip.

### 6. `set_datetime` never sets RESET before writing. Fixed (PRD-04): RESET on, burst write, RESET off.

`src/internal/update.rs:38-43` only clears Control bit 0 after the writes. If RESET was not already set, clearing it does nothing. The manual's procedure (p.42, 4.13 "RESET BIT FUNCTION") is:

1. Set RESET to 1 "to prevent a timer update while setting the time". This holds the prescaler (F2 to F14) in reset, stops the 1 Hz tick and clears 100th Seconds to 00 (p.20).
2. Write the clock and calendar registers.
3. Release RESET to 0 "to start the time circuits".

Control bits 7:6 are reserved and must stay 0 (p.20), so set and clear RESET by read-modify-write.

### 7. Hundredths cannot be written. Resolved: not a bug. Documented as read-only on `DeviceClockData` (PRD-04).

The manual (p.11-12) marks 10h "100th Seconds (Read Only)". It is cleared to 00 when the Seconds register is written or RESET is set. The firmware's `hundredths` value (`external_rtc.rs:48`) is ignored, which is correct, but it is misleading: document on `DeviceClockData` that `hundredths` is read-only. Sub-second accuracy comes from releasing RESET at the right moment, for example writing `seconds + 1` and releasing RESET at the next whole second of NTP time (see item 14).

### 8. The driver uses a raw `u8` for the weekday. Fixed (PRD-04): `weekday` is now the `Weekday` enum.

`DeviceClockData.weekday` is a raw `u8` with no type and no documentation.

- `now()` returns the raw weekday byte, a single bit per day (`src/internal/now.rs:37`).
- `set_datetime` writes it unchecked (`src/internal/update.rs:35`).
- `Weekday::from` maps any invalid value to Sunday (`src/models.rs:213`), so bad data is hidden.

Fix options:

- Use the `Weekday` enum in `DeviceClockData`.
- Or, at minimum, validate that exactly one bit is set and document the single-bit encoding.

### 9. No validation on write. Fixed (PRD-04): out-of-range fields return `DeviceError::InvalidValue`.

`dec_to_bcd` (`src/models.rs:466`) gives a wrong BCD for 100-159 and overflows at 160 or more, which panics in debug builds. No ranges are checked. The manual's ranges (p.12-14) are: seconds and minutes 00-59, hours 00-23 (24-hour only), date 01-31, month 01-12, year 00-99. Return an error variant instead.

---

## P1: Correctness and robustness

### 10. Reads and writes are not atomic. Fixed (PRD-04): burst read with the seconds-59 re-read, and a burst write.

`now()` makes 8 separate I2C transactions and `set_datetime` makes 7. A rollover between transactions can give a torn time, for example 12:59:59 read as 13:59:59.

The manual says the time registers "cannot be frozen" during a read (p.10, p.41), so even a burst read can tear. Its procedure (p.41, 4.12):

1. Read all time and calendar registers. The register address auto-increments on reads and writes (p.10, p.51-52), so one `write_read` from 0x10 for 8 bytes does it. The read must finish within one second.
2. If Seconds is 59, read again.
3. If Seconds is still 59, the first read is valid. Otherwise the second read is valid.

Writes should be one burst `write` from 0x11 for 7 bytes, inside the RESET sequence of item 6. Also mask the always-0 bits on read (p.12-13): seconds and minutes `0x7f`, hours and date `0x3f`, month `0x1f`, weekday `0x7f`.

### 11. No check that the stored time is valid. Fixed (PRD-04): `read_now` returns `DeviceError::TimeInvalid` while V2F is set, and `set_datetime` clears V1F/V2F.

The driver never reads the Flag register (0x1E) for V1F/V2F, the voltage-low flags. An unset chip, or one that lost backup power, is reported as a real time.

The manual (p.19, p.24) says:

- V2F is set at power-on and when the supply drops below VLOW2, meaning "the data in the device are no longer valid. All registers must be initialized".
- V1F is set at power-on and below VLOW1 (1.2 V), meaning temperature compensation stopped.
- Writing 0 to either flag clears both.

The capture shows `00:07:07, Saturday, 00 January 2000`. That is an unset chip: V2F would have been set. Options:

- Return an error such as `DeviceError::TimeInvalid` while V2F is set (the Linux driver does this).
- Or expose the flag state.
- Either way, clear V1F/V2F at the end of `set_datetime`.

### 12. A date of `00` was read from the chip. Resolved: power-on garbage, not a bug.

The manual (p.13, p.24) gives the power-on value of every time and calendar register as undefined ("XX"), and says the Date register "has to be replaced by a valid initial value (01 to 31)". So `00` and the weekday "Saturday" in the capture are both arbitrary power-on contents. The fix is item 11: detect V2F and refuse the reading.

### 13. Year and century handling is inconsistent. Fixed: `CurrentYear` accepts only 2000-2099 via `TryFrom<u16>`, the builder defaults to 2000-01-01 (Saturday), `Year`/`set_century` are removed, and the formatter always prints 20xx.

- The chip stores a 2-digit year (00-99). The "2000" in the capture comes from `ReadingFormatter`'s default `Year::TwentyFirstCentury` (`src/models.rs:362-363`), not from the chip.
- `DateTimeBuilder::new()` defaults to 1970-01-01, Thursday (`src/models.rs:388-390`). Written to the chip, that reads back as **2070**.
- `CurrentYear::new` maps 1970 and 2070 to the same byte. It panics below 1970 (`src/models.rs:110-112`) and silently truncates from 2256. Its panic message says "greater than 1970", but 1970 itself is accepted.
- The `u8` payload of `Year` (for example `TwentyFirstCentury(20)`) is ignored by `pad_year`.

The manual settles the range: "Leap years are correctly handled from 2000 to 2099" (p.13-14), so support 2000-2099 only, and drop the 1970 path and `Year::TwentiethCentury`. The chip has no default date: power-on values are undefined (p.24). The builder can still default to 2000-01-01 (a Saturday), but only as a placeholder.

### 14. The firmware sets the RTC with a stale SNTP result. Confirmed, in the firmware.

The SNTP result goes through a channel, and `external_rtc_task` only reads it after its own 10 s sleep (`external_rtc.rs:21,41`). The time written can therefore be up to about 10 s old.

By comparison, the capture shows an NTP offset of -0.73 s, a 54 ms round trip and a root dispersion of about 1 ms, so this delay dominates the error. Two possible fixes:

- Write the RTC as soon as the result arrives (await the channel).
- Or add the time elapsed since the reply was received.

Also, `set_datetime(...).expect(...)` (`external_rtc.rs:60`) panics the task on any bus error.

### 15. Several types users need are unreachable. Fixed: `Weekday`, `Month`, `CurrentYear` and `DateTimeBuilder` are exported from the crate root.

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
