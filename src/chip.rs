use crate::error::DriverError;
use crate::internal::now::Readable;
use crate::internal::update::Updatable;
use crate::{DeviceClockData, Driver};

use core::fmt::{self, Debug, Display};
use embedded_hal::i2c::{AddressMode, I2c, SevenBitAddress, TenBitAddress};

/// Device error type which carries the bus error.
#[derive(Debug)]
pub enum DeviceError<E> {
    /// I2C bus error.
    Bus(E),
    /// A clock field passed to `set_datetime` is out of range.
    InvalidValue,
    /// The chip's time is not valid (power was lost, or it was never set).
    TimeInvalid,
}

impl<E> From<DriverError<E>> for DeviceError<E> {
    fn from(e: DriverError<E>) -> Self {
        match e {
            DriverError::I2c(e) => DeviceError::Bus(e),
            DriverError::InvalidValue => DeviceError::InvalidValue,
            DriverError::TimeInvalid => DeviceError::TimeInvalid,
        }
    }
}

/// Human-readable message for each device error.
impl<E: Debug> Display for DeviceError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeviceError::Bus(e) => write!(f, "I2C bus error: {e:?}"),
            DeviceError::InvalidValue => f.write_str("clock value out of range"),
            DeviceError::TimeInvalid => f.write_str("RTC time is invalid (not set or power lost)"),
        }
    }
}

impl<E: Debug> core::error::Error for DeviceError<E> {}

/// Describes how the chip is addressed. It does not own the bus.
pub trait I2cAddressing {
    type Mode: AddressMode + Copy;

    fn address(&self) -> Self::Mode;
}

/// I2C descriptor: just the address, 7-bit by default, 10-bit via [`TenBitAddress`].
#[derive(Debug, Clone, Copy)]
pub struct I2cInterface<M: AddressMode + Copy = SevenBitAddress> {
    address: M,
}

impl<M: AddressMode + Copy> I2cInterface<M> {
    pub fn new(address: M) -> Self {
        Self { address }
    }
}

/// Default chip address. Check this against the datasheet.
impl Default for I2cInterface<SevenBitAddress> {
    fn default() -> Self {
        Self { address: 0x32 }
    }
}

impl<M: AddressMode + Copy> I2cAddressing for I2cInterface<M> {
    type Mode = M;
    fn address(&self) -> M {
        self.address
    }
}

/// Device configuration
///
/// `non_exhaustive`: construct via `Default` so fields can be added later.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct Config;

/// RTC clock chip
pub struct Device<B, I: I2cAddressing> {
    iface: I,
    config: Config,
    driver: Driver<B, I::Mode>,
}

impl<B, I> Device<B, I>
where
    I: I2cAddressing,
    B: I2c<I::Mode>,
{
    pub fn new(bus: B, iface: I, config: Config) -> Self {
        let driver = Driver::new(bus, iface.address());
        Self {
            iface,
            config,
            driver,
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn address(&self) -> I::Mode {
        self.iface.address()
    }

    /// Fetch the latest reading from the internal module.
    ///
    /// # Errors
    ///
    /// Returns a [`DeviceError`]
    pub fn read_now(&mut self) -> Result<DeviceClockData, DeviceError<B::Error>>
    where
        I: I2cAddressing<Mode = SevenBitAddress>,
        B: I2c<SevenBitAddress>,
    {
        let mut data = DeviceClockData::default();

        data.now(&mut self.driver)?;

        Ok(data)
    }

    /// Update the internal module.
    ///
    /// # Errors
    ///
    /// Returns a [`DeviceError`]
    pub fn set_datetime(&mut self, data: &DeviceClockData) -> Result<(), DeviceError<B::Error>>
    where
        I: I2cAddressing<Mode = SevenBitAddress>,
        B: I2c<SevenBitAddress>,
    {
        data.set_datetime(&mut self.driver)?;

        Ok(())
    }

    /// PLACEHOLDER register: replace with a real one from the datasheet.
    pub fn chip_id(&mut self) -> Result<u8, DeviceError<B::Error>> {
        let mut b = [0u8];
        self.driver.read_reg(0x0F, &mut b)?;

        Ok(b[0])
    }

    /// Give the bus and interface back to the caller.
    pub fn release(self) -> (B, I) {
        (self.driver.release(), self.iface)
    }
}

// Convenience constructors (callers rarely name I2cInterface)

/// Create new [`Device`] with a default 7-bit address `0x32`.
impl<B: I2c> Device<B, I2cInterface<SevenBitAddress>> {
    pub fn new_i2c(bus: B, config: Config) -> Self {
        let driver = Driver::with_default_address(bus);
        let iface = I2cInterface::new(driver.address());
        Self {
            iface,
            config,
            driver,
        }
    }
}

/// Any address mode, explicit address (7-bit `u8` or 10-bit `u16`).
impl<B, M> Device<B, I2cInterface<M>>
where
    M: AddressMode + Copy,
    B: I2c<M>,
{
    pub fn new_i2c_with_address(bus: B, address: M, config: Config) -> Self {
        Self::new(bus, I2cInterface::new(address), config)
    }
}

/// 10-bit shortcut; requires a bus implementing `I2c<TenBitAddress>`.
impl<B: I2c<TenBitAddress>> Device<B, I2cInterface<TenBitAddress>> {
    pub fn new_i2c_10bit(bus: B, address: TenBitAddress, config: Config) -> Self {
        Self::new(bus, I2cInterface::new(address), config)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    extern crate std;
    use std::vec;

    use super::*;
    use embedded_hal_mock::eh1::i2c::{Mock, Transaction};

    #[test]
    fn reads_chip_id() {
        let expectations = [Transaction::write_read(0x32, vec![0x0F], vec![0x60])];
        let bus = Mock::new(&expectations);

        let mut chip = Device::new_i2c(bus, Config::default());
        assert_eq!(chip.chip_id().unwrap(), 0x60);

        let mut bus = chip.driver.release();
        bus.done()
    }

    const ADDR: u8 = 0x32;
    const FLAG: u8 = 0x1E;
    const CONTROL: u8 = 0x1F;
    const HUNDREDTHS: u8 = 0x10;
    const SECONDS: u8 = 0x11;

    // 2026-12-09 15:03:28.90, Wednesday, as the chip stores it.
    const WED_BLOCK: [u8; 8] = [0x90, 0x28, 0x03, 0x15, 0x08, 0x09, 0x12, 0x26];

    // Run `f` against a mocked bus and assert every expected transaction happened.
    fn with_device<T>(
        expectations: &[Transaction],
        f: impl FnOnce(&mut Device<Mock, I2cInterface>) -> T,
    ) -> T {
        let mut chip = Device::new_i2c(Mock::new(expectations), Config::default());
        let out = f(&mut chip);
        let (mut bus, _) = chip.release();
        bus.done();
        out
    }

    // The 15:03:28 Wednesday sample the chip would report.
    fn wednesday() -> DeviceClockData {
        DeviceClockData {
            hundredths: 0,
            seconds: 28,
            minutes: 3,
            hours: 15,
            weekday: crate::Weekday::Wednesday,
            date: 9,
            month: 12,
            year: 26,
        }
    }

    #[test]
    // A burst read decodes every field and ignores the always-0 bits.
    fn read_now_decodes_burst() {
        let mut block = WED_BLOCK;
        block[1] |= 0x80;
        block[3] |= 0xC0;
        let exp = [
            Transaction::write_read(ADDR, vec![FLAG], vec![0x00]),
            Transaction::write_read(ADDR, vec![HUNDREDTHS], block.to_vec()),
        ];

        let t = with_device(&exp, |c| c.read_now()).unwrap();

        assert_eq!(t.hundredths, 90);
        assert_eq!((t.hours, t.minutes, t.seconds), (15, 3, 28));
        assert_eq!(t.weekday, crate::Weekday::Wednesday);
        assert_eq!((t.date, t.month, t.year), (9, 12, 26));
    }

    #[test]
    // V2F set means the time is invalid, and no time registers are read.
    fn read_now_rejects_v2f() {
        let exp = [Transaction::write_read(ADDR, vec![FLAG], vec![0x03])];

        let r = with_device(&exp, |c| c.read_now());

        assert!(matches!(r, Err(DeviceError::TimeInvalid)));
    }

    #[test]
    // A read at :59 is repeated and the rolled-over second read wins.
    fn read_now_rereads_at_59_rollover() {
        let first = [0x99, 0x59, 0x03, 0x15, 0x08, 0x09, 0x12, 0x26];
        let second = [0x01, 0x00, 0x04, 0x15, 0x08, 0x09, 0x12, 0x26];
        let exp = [
            Transaction::write_read(ADDR, vec![FLAG], vec![0x00]),
            Transaction::write_read(ADDR, vec![HUNDREDTHS], first.to_vec()),
            Transaction::write_read(ADDR, vec![HUNDREDTHS], second.to_vec()),
        ];

        let t = with_device(&exp, |c| c.read_now()).unwrap();

        assert_eq!((t.minutes, t.seconds), (4, 0));
    }

    #[test]
    // A read at :59 that is still :59 on the repeat keeps the first data.
    fn read_now_rereads_at_59_confirmed() {
        let first = [0x10, 0x59, 0x03, 0x15, 0x08, 0x09, 0x12, 0x26];
        let second = [0x60, 0x59, 0x03, 0x15, 0x08, 0x09, 0x12, 0x26];
        let exp = [
            Transaction::write_read(ADDR, vec![FLAG], vec![0x00]),
            Transaction::write_read(ADDR, vec![HUNDREDTHS], first.to_vec()),
            Transaction::write_read(ADDR, vec![HUNDREDTHS], second.to_vec()),
        ];

        let t = with_device(&exp, |c| c.read_now()).unwrap();

        assert_eq!((t.minutes, t.seconds, t.hundredths), (3, 59, 10));
    }

    #[test]
    // A weekday byte with more than one bit set is reported as invalid time.
    fn read_now_rejects_bad_weekday() {
        let mut block = WED_BLOCK;
        block[4] = 0x03;
        let exp = [
            Transaction::write_read(ADDR, vec![FLAG], vec![0x00]),
            Transaction::write_read(ADDR, vec![HUNDREDTHS], block.to_vec()),
        ];

        let r = with_device(&exp, |c| c.read_now());

        assert!(matches!(r, Err(DeviceError::TimeInvalid)));
    }

    #[test]
    // set_datetime follows RESET on, burst write, RESET off, flag clear.
    fn set_datetime_sequence() {
        let exp = [
            // Reserved bits 7:6 read back set must be written as 0; EIE (bit 2) is kept.
            Transaction::write_read(ADDR, vec![CONTROL], vec![0xC4]),
            Transaction::write(ADDR, vec![CONTROL, 0x05]),
            Transaction::write(
                ADDR,
                vec![SECONDS, 0x28, 0x03, 0x15, 0x08, 0x09, 0x12, 0x26],
            ),
            Transaction::write(ADDR, vec![CONTROL, 0x04]),
            Transaction::write_read(ADDR, vec![FLAG], vec![0x13]),
            Transaction::write(ADDR, vec![FLAG, 0x10]),
        ];

        with_device(&exp, |c| c.set_datetime(&wednesday())).unwrap();
    }

    #[test]
    // Out-of-range fields are rejected before any bus traffic.
    fn set_datetime_rejects_out_of_range() {
        let bad = [
            DeviceClockData {
                hours: 24,
                ..wednesday()
            },
            DeviceClockData {
                month: 13,
                ..wednesday()
            },
            DeviceClockData {
                month: 0,
                ..wednesday()
            },
            DeviceClockData {
                date: 0,
                ..wednesday()
            },
            DeviceClockData {
                seconds: 60,
                ..wednesday()
            },
            DeviceClockData {
                year: 100,
                ..wednesday()
            },
        ];

        for d in bad {
            let r = with_device(&[], |c| c.set_datetime(&d));
            assert!(matches!(r, Err(DeviceError::InvalidValue)), "{d:?}");
        }
    }

    #[test]
    // Only single-bit weekday bytes convert, and 0-6 offsets map to the right day.
    fn weekday_conversions() {
        use crate::Weekday;

        for bad in [0u8, 3, 0x80, 0xFF] {
            assert_eq!(Weekday::try_from(bad), Err(bad));
        }
        assert_eq!(Weekday::try_from(64), Ok(Weekday::Saturday));
        assert_eq!(Weekday::from_sunday_zero_offset(0), Some(Weekday::Sunday));
        assert_eq!(
            Weekday::from_sunday_zero_offset(3),
            Some(Weekday::Wednesday)
        );
        assert_eq!(Weekday::from_sunday_zero_offset(6), Some(Weekday::Saturday));
        assert_eq!(Weekday::from_sunday_zero_offset(7), None);
    }

    #[test]
    fn current_year_accepts_only_2000_to_2099() {
        use crate::CurrentYear;

        for bad in [0u16, 1970, 1999, 2100, 2256] {
            assert_eq!(CurrentYear::try_from(bad), Err(bad));
        }
        let y = CurrentYear::try_from(2026).unwrap();
        assert_eq!((y.value(), y.full()), (26, 2026));
        assert_eq!(CurrentYear::try_from(2099).unwrap().value(), 99);
        assert_eq!(CurrentYear::default().full(), 2000);
    }

    #[test]
    fn builder_defaults_to_2000_01_01_saturday() {
        use crate::{DateTimeBuilder, Weekday};

        let d = DateTimeBuilder::new().build();

        assert_eq!((d.full_year(), d.month, d.date), (2000, 1, 1));
        assert_eq!(d.weekday, Weekday::Saturday);
    }

    #[test]
    fn builder_output_round_trips_through_the_chip() {
        use crate::{CurrentYear, DateTimeBuilder, Month, ReadingFormatter, Weekday};
        use std::string::ToString;

        let d = DateTimeBuilder::new()
            .year(CurrentYear::try_from(2026).unwrap())
            .month(Month::December)
            .date(9)
            .weekday(Weekday::Wednesday)
            .hours(15)
            .minutes(3)
            .seconds(28)
            .build();
        let exp = [
            Transaction::write_read(ADDR, vec![CONTROL], vec![0x00]),
            Transaction::write(ADDR, vec![CONTROL, 0x01]),
            Transaction::write(
                ADDR,
                vec![SECONDS, 0x28, 0x03, 0x15, 0x08, 0x09, 0x12, 0x26],
            ),
            Transaction::write(ADDR, vec![CONTROL, 0x00]),
            Transaction::write_read(ADDR, vec![FLAG], vec![0x03]),
            Transaction::write(ADDR, vec![FLAG, 0x00]),
            Transaction::write_read(ADDR, vec![FLAG], vec![0x00]),
            Transaction::write_read(ADDR, vec![HUNDREDTHS], WED_BLOCK.to_vec()),
        ];

        let read = with_device(&exp, |c| {
            c.set_datetime(&d)?;
            c.read_now()
        })
        .unwrap();

        assert_eq!(read.full_year(), 2026);
        assert_eq!(
            ReadingFormatter::new(read).to_string(),
            "15:03:28, Wednesday, 09 December 2026"
        );
    }
}
