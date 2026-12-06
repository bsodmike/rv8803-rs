# PRD-02

# PRD: Internal Register Access Abstraction for the RTC Driver

## 1. Objective

Refactor the RTC register-access architecture to eliminate direct I²C bus access from RTC-specific register implementations.

The goal is to centralise hardware transport operations within `Driver<I2C, M>` while allowing higher-level components such as `ClockRegisters` and `ClockData` to perform register operations without knowing about the underlying I²C implementation.

The public API must expose `DeviceError<E>` rather than internal `DriverError<E>`.

The proposed architecture introduces an internal `RegisterAccess` trait that separates register access from hardware transport.

## 2. Current Architecture

There are currently two register-access layers:

### Driver

`Driver<I2C, M>`:

- Owns the I²C bus.
- Owns the device address.
- Implements generic register reads.
- Implements generic register writes.
- Handles I²C transport errors.
- Converts underlying I²C errors into `DriverError<E>`.

Current implementation:

```rust
impl<I2C, M> Driver<I2C, M>
where
    M: AddressMode + Copy,
    I2C: I2c<M>,
    I2C::Error: Into<DriverError<I2C::Error>>,
{
    pub fn new(i2c: I2C, addr: M) -> Self {
        Driver { addr, i2c }
    }

    pub(crate) fn read_reg(
        &mut self,
        reg: u8,
        buf: &mut [u8],
    ) -> Result<(), DriverError<I2C::Error>> {
        self.i2c.write_read(self.addr, &[reg], buf)?;
        Ok(())
    }

    pub(crate) fn write_reg(
        &mut self,
        reg: u8,
        val: u8,
    ) -> Result<(), DriverError<I2C::Error>> {
        self.i2c.write(self.addr, &[reg, val])?;
        Ok(())
    }
}
```

### ClockRegisters

`ClockRegisters` currently:

- Stores its own device address.
- Receives an I²C bus reference for every operation.
- Implements RTC-specific register access.
- Directly invokes `embedded_hal::i2c::I2c`.

This duplicates transport responsibilities already handled by `Driver`.

It also bypasses the `Driver` abstraction, resulting in two separate paths for communicating with the same device.

## 3. Proposed Architecture

Introduce an internal `RegisterAccess` trait.

The responsibility of each component will be:

| Component        | Responsibility                                        |
| ---------------- | ----------------------------------------------------- |
| `Chip`           | Public device API and ownership                       |
| `ClockData`      | RTC data representation and decoding                  |
| `ClockRegisters` | RTC register definitions and mapping                  |
| `RegisterAccess` | Internal register-access abstraction                  |
| `Driver`         | I²C transport, address management and internal errors |
| `embedded-hal`   | Underlying hardware interface                         |

The resulting dependency flow:

```text
Public API
    |
    v
Chip::rtc_now()
    |
    v
ClockData
    |
    v
ClockRegisters
    |
    v
RegisterAccess
    |
    v
Driver<I2C, M>
    |
    v
embedded-hal I2C
```

## 4. Implementation Requirements

### 4.1 Introduce RegisterAccess

Location: `src/internal.rs` or an appropriate internal module.

Define the trait:

```rust
pub(crate) trait RegisterAccess {
    type Error;

    fn read_register(
        &mut self,
        reg: u8,
    ) -> Result<u8, Self::Error>;

    fn write_register(
        &mut self,
        reg: u8,
        value: u8,
    ) -> Result<(), Self::Error>;
}
```

Requirements:

- The trait must remain crate-private.
- It must not depend on `embedded-hal`.
- It must not expose I²C address types.
- It must provide generic single-byte register reads and writes.
- The associated error type must allow implementations to define their own error representation.

The register address is represented by `u8`, keeping the abstraction independent of RTC-specific register definitions.

### 4.2 Implement RegisterAccess for Driver

Implement the trait for `Driver<I2C, M>`.

```rust
impl<I2C, M> RegisterAccess for Driver<I2C, M>
where
    M: AddressMode + Copy,
    I2C: I2c<M>,
    I2C::Error: Into<DriverError<I2C::Error>>,
{
    type Error = DriverError<I2C::Error>;

    fn read_register(
        &mut self,
        reg: u8,
    ) -> Result<u8, Self::Error> {
        let mut data = [0u8];

        self.read_reg(reg, &mut data)?;

        Ok(data[0])
    }

    fn write_register(
        &mut self,
        reg: u8,
        value: u8,
    ) -> Result<(), Self::Error> {
        self.write_reg(reg, value)
    }
}
```

Requirements:

- Reuse the existing `read_reg()` implementation.
- Reuse the existing `write_reg()` implementation.
- Do not duplicate I²C transactions.
- Do not expose the underlying bus.
- Preserve existing `DriverError` conversion behaviour.
- Support the generic address mode `M`.

### 4.3 Refactor ClockRegisters

Remove the device address from `ClockRegisters`.

The structure should no longer store transport-related information.

Proposed structure:

```rust
#[derive(Debug, Copy, Clone, Default)]
pub struct ClockRegisters;
```

Refactor register access methods to accept an implementation of `RegisterAccess`.

```rust
impl ClockRegisters {
    pub fn read_register<R: RegisterAccess>(
        &mut self,
        access: &mut R,
        register: Register,
    ) -> Result<u8, R::Error> {
        access.read_register(register.address())
    }

    pub fn write_register<R: RegisterAccess>(
        &mut self,
        access: &mut R,
        register: Register,
        byte: u8,
    ) -> Result<(), R::Error> {
        access.write_register(register.address(), byte)
    }
}
```

Additional methods such as `read_register_by_addr()` and `write_register_by_addr()` can be retained where required.

They must use `RegisterAccess` rather than accepting an I²C bus.

Requirements:

- Remove `device_address`.
- Remove direct `embedded-hal` imports.
- Remove direct I²C dependencies from RTC register operations.
- Preserve the existing RTC register map.
- Preserve existing register-address conversion through `Register::address()`.

### 4.4 Refactor Readable

The existing `Readable` implementation accepts an I²C bus, an address and a separate mutable data parameter.

This is unnecessarily coupled to the transport layer.

The new implementation should accept a mutable reference to any `RegisterAccess` implementation.

Proposed trait:

```rust
pub trait Readable {
    fn now<R: RegisterAccess>(
        &mut self,
        access: &mut R,
    ) -> Result<(), R::Error>;
}
```

Remove the following from the existing implementation:

- Generic `I2C` parameter.
- `embedded_hal::i2c::I2c` trait bound.
- `SevenBitAddress` dependency.
- Explicit device address parameter.
- Separate `data: &mut ClockData` parameter.

The `ClockData` receiver already provides mutable access to the destination structure.

### 4.5 Implement Readable for ClockData

Proposed implementation:

```rust
impl Readable for ClockData {
    fn now<R: RegisterAccess>(
        &mut self,
        access: &mut R,
    ) -> Result<(), R::Error> {
        let mut cregs = ClockRegisters;

        self.hundredths = bcd_to_dec(
            cregs.read_register(
                access,
                Register::Hundredths,
            )?
        );

        self.seconds = bcd_to_dec(
            cregs.read_register(
                access,
                Register::Seconds,
            )?
        );

        self.minutes = bcd_to_dec(
            cregs.read_register(
                access,
                Register::Minutes,
            )?
        );

        self.hours = bcd_to_dec(
            cregs.read_register(
                access,
                Register::Hours,
            )?
        );

        self.date = bcd_to_dec(
            cregs.read_register(
                access,
                Register::Date,
            )?
        );

        self.month = bcd_to_dec(
            cregs.read_register(
                access,
                Register::Month,
            )?
        );

        self.year = bcd_to_dec(
            cregs.read_register(
                access,
                Register::Year,
            )?
        );

        self.weekday = cregs.read_register(
            access,
            Register::Weekday,
        )?;

        Ok(())
    }
}
```

#### Atomic update consideration

The implementation above updates `ClockData` field by field.

If a register read fails partway through, the structure will contain partially updated data.

Prefer constructing a temporary `ClockData` and assigning it to `self` only after all register reads succeed.

This ensures that a failed read leaves the original data unchanged.

The implementation should therefore use the equivalent of:

```rust
let latest = ClockData {
    hundredths: ...,
    seconds: ...,
    minutes: ...,
    hours: ...,
    date: ...,
    month: ...,
    year: ...,
    weekday: ...,
};

*self = latest;
```

### 4.6 Implement Chip::rtc_now()

The public `Chip` API should use its existing owned `Driver`.

There is no need to call `release()`.

Proposed implementation:

```rust
pub fn rtc_now(
    &mut self,
) -> Result<ClockData, DeviceError<B::Error>>
where
    I: ChipInterface<Mode = SevenBitAddress>,
    B: I2c<SevenBitAddress>,
{
    let mut data = ClockData::default();

    data.now(&mut self.driver)?;

    Ok(data)
}
```

Requirements:

- Do not consume `self`.
- Do not release the I²C bus.
- Do not require callers to provide an I²C bus.
- Do not require callers to provide a device address.
- Use the existing driver-owned bus and address.
- Restrict RTC access to seven-bit addressing.
- Return the public `DeviceError` type.

The existing conversion from `DriverError<E>` to `DeviceError<E>` should handle internal error translation.

Example:

```rust
impl<E> From<DriverError<E>> for DeviceError<E> {
    fn from(e: DriverError<E>) -> Self {
        match e {
            DriverError::I2c(e) => DeviceError::Bus(e),
        }
    }
}
```

This keeps internal error types out of the public API.

## 5. Error Handling

The architecture must preserve the separation between internal and public errors.

### Internal error

```rust
pub enum DriverError<E> {
    I2c(E),
}
```

This type is used internally by `Driver`.

### Public error

```rust
pub enum DeviceError<E> {
    Bus(E),
    ClockRead(String),
}
```

This type represents errors exposed to library consumers.

The `RegisterAccess` implementation for `Driver` returns `DriverError<I2C::Error>`.

The public `Chip::rtc_now()` converts that into `DeviceError<B::Error>` through the existing `From` implementation.

External users should not need to know about `DriverError`.

## 6. Testing Requirements

### Unit tests

Test the following:

1. `ClockRegisters` reads the correct register addresses.
2. `ClockRegisters` writes the correct register addresses.
3. `ClockData::now()` reads all required RTC registers.
4. BCD conversion is applied correctly to the appropriate fields.
5. Weekday is read directly without BCD conversion.
6. A register-read failure propagates correctly.
7. A failed read does not partially update `ClockData` if atomic updates are implemented.

### Driver tests

Verify:

1. `RegisterAccess` works with the existing `Driver`.
2. Register reads use the driver's configured address.
3. Register writes use the driver's configured address.
4. I²C errors propagate through `DriverError`.

### Public API tests

Verify:

1. `Chip::rtc_now()` works without releasing the driver.
2. The caller retains ownership of `Chip`.
3. The method returns `ClockData` on success.
4. Internal `DriverError` variants are translated into `DeviceError`.
5. RTC access is unavailable for unsupported address modes.

### Mocking

`RegisterAccess` should make it possible to test RTC decoding independently of actual I²C hardware.

A mock implementation can provide predefined register values and simulated errors.

This avoids requiring a physical device for basic RTC decoding tests.

## 7. Compatibility and Design Constraints

- Keep `RegisterAccess` crate-private.
- Keep `Driver` responsible for hardware transport.
- Keep RTC-specific register definitions outside `Driver`.
- Avoid exposing the underlying I²C bus.
- Avoid duplicating I²C transaction logic.
- Preserve generic support for `AddressMode`.
- Keep the public API independent of internal driver implementation.
- Preserve the existing public `DeviceError` abstraction.

## 8. Expected Outcome

After this refactor, the public usage should be straightforward:

```rust
let mut chip = Chip::new_i2c(bus, config);

let time = chip.rtc_now()?;
```

The caller does not need to know:

- Which I²C bus implementation is being used.
- How the device address is managed.
- How register reads are implemented.
- How RTC register addresses are mapped.
- How internal driver errors are represented.

The library retains full control over its hardware implementation and can change its internal transport or driver architecture without unnecessarily changing the public API.

## 9. Architectural Principle

**Separate hardware transport from device functionality.**

`Driver` owns the transport.

`ClockRegisters` understands the register map.

`ClockData` understands the RTC data.

`Chip` exposes the public device API.

`RegisterAccess` connects these layers internally without exposing implementation details to external consumers.
