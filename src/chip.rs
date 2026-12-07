use crate::error::DriverError;
use crate::internal::now::Readable;
use crate::internal::update::Updatable;
use crate::{DeviceClockData, Driver};

use alloc::string::String;
use embedded_hal::i2c::{AddressMode, I2c, SevenBitAddress, TenBitAddress};

/// Device error type which carries the bus error.
#[derive(Debug)]
pub enum DeviceError<E> {
    Bus(E),
    ClockRead(String),
}

impl<E> From<DriverError<E>> for DeviceError<E> {
    fn from(e: DriverError<E>) -> Self {
        match e {
            DriverError::I2c(e) => DeviceError::Bus(e),
        }
    }
}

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
}
