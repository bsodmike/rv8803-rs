# PRD: Expose RTC Time Reading via `Chip::now`

**Crate:** `rv8803`
**Status:** Draft
**Scope:** Public API, example, and tests

## 1. Background

The RV-8803 is a real-time clock (RTC), not a sensor. The public API was prototyped around a `chip_id` call, which does not suit an RTC and reads a placeholder register (`0x0F`) that is not a verified RV-8803 register. The natural first operation for an RTC is reading the current date and time.

The internal pieces already exist: `Driver::now` and `read_now` (or `Readable::now`) read the time registers. They are not yet exposed through the public `Chip` type.

## 2. Goals

- Expose a public `Chip::now()` that returns the current date and time.
- Replace the placeholder `chip_id` flow in the example and tests with `now`.
- Verify the behavior against a mock I2C bus with a known BCD-encoded time.
- Remove placeholder code once `now` is wired up.

## 3. Non-Goals

- 10-bit addressing for RTC reads. The RV-8803 is 7-bit only, so RTC methods are pinned to `SevenBitAddress`.
- Alarm, timer, or time-setting APIs (future work).
- Changing the `ChipInterface` trait seam or the `Driver` ownership model.

## 4. Requirements

### 4.1 Public API

Add to `chip.rs`:

```rust
impl<B, I> Chip<B, I>
where
    I: ChipInterface<Mode = SevenBitAddress> + Foo,
    B: I2c<SevenBitAddress>,
{
    pub fn now(&mut self) -> Result<ClockData, PublicError<B::Error>> {
        Ok(self.driver.now()?) // DriverError -> PublicError via From
    }
}
```

| Requirement | Detail |
|---|---|
| Return type | `Result<ClockData, PublicError<B::Error>>` |
| Error conversion | `DriverError<E>` converts to `PublicError<E>` through the existing `From` impl |
| Addressing | 7-bit only, enforced by the `Mode = SevenBitAddress` bound |
| `ClockData` | Must implement `Debug` (satisfied today via `Readable: Debug`) |

### 4.2 Example (`examples/basic.rs`)

`run` is updated to read the time instead of a chip ID:

```rust
let mut chip = Chip::new_i2c(bus, ChipConfig::default());
println!("now: {:?}", chip.now().unwrap());
```

If the explicit-path demo is kept, it constructs the chip with `Chip::new(bus, I2cInterface::new(0x32u8), ChipConfig::default())` and calls `now()` again.

### 4.3 Mock data

`now` performs eight single-register reads. Each is a `write_read` of one register address returning one byte. Values are BCD-encoded, except the weekday, which is read as a raw byte.

Example expectations for 12:34:56.78 on 2024-05-17:

```rust
let expectations = [
    Transaction::write_read(0x32, vec![0x10], vec![0x78]), // hundredths
    Transaction::write_read(0x32, vec![0x11], vec![0x56]), // seconds
    Transaction::write_read(0x32, vec![0x12], vec![0x34]), // minutes
    Transaction::write_read(0x32, vec![0x13], vec![0x12]), // hours
    Transaction::write_read(0x32, vec![0x15], vec![0x17]), // date
    Transaction::write_read(0x32, vec![0x16], vec![0x05]), // month
    Transaction::write_read(0x32, vec![0x17], vec![0x24]), // year
    Transaction::write_read(0x32, vec![0x14], vec![0x20]), // weekday
];
```

> **Warning:** The register addresses above come from memory of the RV-8803 register map and are **unverified**. The `registers` module (`Register::*`) is the source of truth. Take the register bytes from it, and take the read order from `Readable::now`: hundredths, seconds, minutes, hours, date, month, year, weekday.

### 4.4 Tests

| Test | Asserts |
|---|---|
| `now_reads_known_time` | The mock is driven with the expectations above, and the returned `ClockData` equals the expected decoded values |
| `now_propagates_bus_error` | A mock transaction that errors produces `PublicError::Bus(_)` |
| Both | `bus.done()` is called after `chip.release()` to confirm all expectations were consumed |

### 4.5 Cleanup

Once `now` is wired up and tested:

- Remove `chip_id` and `PLACEHOLDER_ID_REG` (and the commented placeholder code, if present).
- Remove or replace the `PLACEHOLDER` comments on `Driver::read_reg` and `Driver::write_reg`. Keep them only if they are used by real register accessors.
- Remove the placeholder `0x0F`/`0x60` expectations from `examples/basic.rs`.
- Check for `dead_code` warnings on `write_reg` and `read_reg` after the removal.

## 5. Acceptance Criteria

- [ ] `Chip::now()` is public and documented.
- [ ] `cargo build` and `cargo test` pass on macOS and Linux.
- [ ] `cargo run --example basic` runs on macOS (mock) and on Linux (mock or real bus).
- [ ] The mock test asserts a known decoded time, not just that the call succeeds.
- [ ] No placeholder register constants remain in the public path.
- [ ] `grep -rn "Into<DriverError" src/` returns nothing.

## 6. Risks and Open Questions

| Item | Risk / Question | Mitigation |
|---|---|---|
| Register map | Addresses in the mock may not match the real chip | Derive expectations from `registers::Register` and verify against the datasheet |
| BCD decoding | Hours may use a 12/24-hour flag, and weekday is a bit mask, not BCD | Confirm how `bcd_to_dec` and the weekday field are meant to be interpreted |
| Non-atomic read | Eight separate reads can straddle a seconds rollover | Consider a burst read of the time registers, or the chip's update-hold mechanism, in a later iteration |
| `Readable` design | `Readable::now` is invoked on a throwaway `ClockData`, which is awkward | Optionally replace with a free function `read_now(i2c, addr)` and drop the trait unless more readers are planned |
| 10-bit support | RTC code is 7-bit only | Accepted. `Chip<B, I>` supports 10-bit generically, but `now` is only available for 7-bit |

## 7. Milestones

1. Add `Chip::now` and update the example.
2. Add mock tests with verified register values.
3. Remove placeholder `chip_id` and comments.
4. (Optional) Refactor `Readable` into a free function, and investigate burst reads.

