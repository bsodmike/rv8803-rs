# PRD-04: Driver correctness (weekday type, validation, invalid-time detection)

**Crate:** `rv8803`
**Status:** Implemented (2026-12-10)
**Decision record:** `docs/adrs/2026-12-10.adr-driver-correctness-api.md`
**Review learnings and open items:** `docs/adrs/2026-12-10.adr-driver-review-learnings.md`
**Source of truth:** `datasheets/RV-8803-C7_App-Manual.pdf` Rev. 1.7 (cited as "manual p.N")

## 1. Background

The firmware's log showed the RTC reporting `00:07:07, Saturday, 00 January 2000`. That was power-on garbage: every time register is undefined after power-on (manual p.24). Separately, the firmware wrote the weekday as 0-6, while the chip needs exactly one of bits 0-6 set (p.13).

The driver had four gaps:

- It never checked the V2F flag.
- It used a bare `u8` for the weekday.
- It did not validate values before BCD encoding.
- It accessed the time one register at a time, without the manual's set and read procedures.

## 2. Goals

- Make an invalid weekday impossible to construct.
- Reject out-of-range values before anything is written to the chip.
- Refuse to report a time the chip itself marks as invalid.
- Read and set the time following the manual's procedures.

## 3. Non-Goals

- Year and century types: done separately afterwards, with 2000-2099 only.
- Aligning the time to the sub-second when setting it (open).
- Removing `chip_id` (open), and the remaining CI warnings (since fixed).
- Changes to downstream firmware.

## 4. Requirements

### 4.1 Public API (breaking)

- `DeviceClockData.weekday` is `Weekday`, and `Weekday` is exported from the crate root.
  - `Weekday` is `#[repr(u8)]`, with Sunday = 1 (bit 0) through Saturday = 64 (bit 6).
  - `TryFrom<u8> for Weekday` accepts only single-bit values in bits 0-6. Its error returns the rejected byte.
  - `Weekday::from_sunday_zero_offset(n: u8) -> Option<Weekday>` maps 0-6 to a weekday.
  - The old inherent `Weekday::from`, which turned invalid input into Sunday, is removed.
- `DeviceError<E>` is `Bus(E) | InvalidValue | TimeInvalid`.
  - It implements `Display` and `core::error::Error` for `E: Debug`.
  - `ClockRead(String)` is removed, and the crate no longer uses `alloc`.
- `DeviceClockData.hundredths` is documented as read-only, and `set_datetime` ignores it.

### 4.2 `Device::read_now`

1. Read Flag (0x1E). If V2F (bit 1) is set, return `TimeInvalid` without reading the time.
2. Burst-read 8 bytes from 0x10 (100th Seconds through Year) in one transaction.
3. If Seconds = 59, read again. Use the second read if its seconds differ (p.41).
4. Mask the always-0 bits:
   - seconds and minutes: `0x7f`
   - hours and date: `0x3f`
   - month: `0x1f`
   - weekday: `0x7f`

   A weekday byte that is not exactly one bit gives `TimeInvalid`.
5. Update the caller's data only when decoding succeeds.

### 4.3 `Device::set_datetime`

1. Validate the fields: seconds and minutes 0-59, hours 0-23, date 1-31, month 1-12, year 0-99. Anything else returns `InvalidValue` before any bus traffic.
2. Read Control (0x1F) and mask the reserved bits 7:6 to 0 (p.20). Write it back with RESET (bit 0) set.
3. Burst-write 7 bytes to 0x11 (Seconds through Year) in one transaction.
4. Release RESET. This is attempted even if step 3 failed, so the clock is not left stopped.
5. Clear V1F and V2F in the Flag register, leaving the other flags as they were.

### 4.4 Internal

- `RegisterAccess` gains `read_registers` and `write_registers` (up to 8 data bytes). Its `Error` must implement `From<ClockError>`.
- `DriverError` gains `InvalidValue` and `TimeInvalid`. Bus errors are mapped explicitly with `map_err(DriverError::I2c)`.

## 5. Acceptance criteria

- [x] `cargo b` shows no new warnings. The 7 warnings that predate this work were fixed separately afterwards.
- [x] `cargo test` passes, covering:
  - [x] burst decode with masked bits
  - [x] V2F rejection with no time read
  - [x] the seconds-59 re-read, in both the rolled-over and confirmed cases
  - [x] rejection of a bad weekday byte
  - [x] the exact `set_datetime` transaction sequence
  - [x] out-of-range rejection with no bus traffic
  - [x] weekday conversions
  - [x] the BCD round trip for 0-99
- [x] `cargo b --example basic` builds, and so do the `--no-default-features`, `rtt-target` and `--all-features` checks.
- [x] `grep -rn alloc src` finds nothing.
- [ ] On hardware: after power-on, `read_now` returns `TimeInvalid`. After `set_datetime` it returns the time that was set, with the correct weekday.

## 6. Migration (firmware)

In firmware that builds `DeviceClockData` from a jiff datetime:

- `weekday: Weekday::from_sunday_zero_offset(datetime.weekday().to_sunday_zero_offset() as u8).expect("weekday 0-6")`
- `year: CurrentYear::try_from(datetime.year() as u16).expect("2000-2099").value()`
- `hundredths: 0`. The register is read-only.
- Treat `Err(DeviceError::TimeInvalid)` from `read_now` as "RTC not set yet", not as a fault.
