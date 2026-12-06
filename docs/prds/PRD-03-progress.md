# Architecture: Separation of Concerns

The design separates RTC-specific functionality from hardware communication. Each component has a clearly defined
responsibility, with `Chip` connecting the RTC logic to the underlying transport through the internal `RegisterAccess`
abstraction.

## 1. Component Responsibilities

| Component        | Responsibility                                   |
|------------------|--------------------------------------------------|
| `Chip`           | Public API, ownership and coordination           |
| `ClockData`      | Date/time representation, reading and updating   |
| `Readable`       | RTC reading operations                           |
| `Updatable`      | RTC writing operations                           |
| `ClockRegisters` | RTC register definitions and register operations |
| `RegisterAccess` | Internal abstraction for register access         |
| `Driver`         | I²C communication, device address and bus errors |
| `embedded-hal`   | Hardware-independent I²C interface               |

## 2. Architecture Diagram

    APPLICATION
         |
         v
    +-----------+
    |   Chip    |
    |-----------|
    | rtc_now() |
    | rtc_set_  |
    | datetime()|
    +-----------+
         |
         v
    +-----------+
    | ClockData |
    |-----------|
    | Readable  |
    | Updatable |
    |-----------|
    | Date/time |
    | BCD logic |
    +-----------+
         |
         v
    +----------------+
    | ClockRegisters |
    |----------------|
    | Register map   |
    | Read / Write   |
    | Bit operations |
    +----------------+
         |
         v
    +-----------------+
    | RegisterAccess  |
    |-----------------|
    | read_register() |
    | write_register()|
    +-----------------+
         |
         v
    +-----------+
    |  Driver   |
    |-----------|
    | I²C       |
    | Address   |
    | Bus errors|
    +-----------+
         |
         v
    +-------------+
    | embedded-hal|
    |-------------|
    | I²C bus     |
    +-------------+
         |
         v
    RTC HARDWARE

## 3. Reading Flow

When the application requests the current RTC time:

    let clock = chip.rtc_now()?;

The operation follows this path:

    Chip::rtc_now()
          |
          v
    ClockData::now()
          |
          v
    ClockRegisters::read_register()
          |
          v
    RegisterAccess::read_register()
          |
          v
    Driver::read_reg()
          |
          v
    embedded-hal I²C
          |
          v
    RTC hardware

The RTC layer determines which registers to read and how to interpret their values. The Driver handles the actual I²C
transaction.

## 4. Writing Flow

When the application updates the RTC:

    chip.rtc_set_datetime(&clock_data)?;

The operation follows this path:

    Chip::rtc_set_datetime()
          |
          v
    ClockData::set_datetime()
          |
          v
    ClockRegisters::write_register()
          |
          v
    RegisterAccess::write_register()
          |
          v
    Driver::write_reg()
          |
          v
    embedded-hal I²C
          |
          v
    RTC hardware

The RTC layer handles date/time conversion and register selection. The Driver handles communication with the hardware.

## 5. Internal Abstraction

`RegisterAccess` is the boundary between the RTC implementation and the transport implementation.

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

The `Driver` implements this trait.

This means `ClockRegisters` does not need to know:

- Which I²C implementation is being used.
- Which device address is configured.
- How I²C transactions are performed.
- Which concrete bus error type is returned.

It only needs the ability to read and write registers.

## 6. Architectural Principle

**The RTC layer knows about registers. The Driver knows about the bus. The Chip connects the two.**

The Driver must remain independent of RTC-specific functionality. It should not implement methods such as `now()` or
`set_datetime()`.

This separation provides:

- **Reusability:** The Driver can support other devices without containing RTC-specific logic.
- **Maintainability:** Register definitions, date/time logic and transport code remain independent.
- **Extensibility:** Different hardware interfaces can implement the same internal `RegisterAccess` abstraction.
- **Encapsulation:** External consumers interact with the public `Chip` API without needing access to internal
  implementation details.

The fundamental design rule is to keep device-specific logic out of the transport layer.