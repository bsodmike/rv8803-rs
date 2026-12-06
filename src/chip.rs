use crate::error::DriverError;
use crate::internal::now::Readable;
use crate::internal::update::Updatable;
use crate::{ClockData, Driver};

use alloc::string::String;
use embedded_hal::i2c::{AddressMode, I2c, SevenBitAddress, TenBitAddress};

/// Public error type; carries the bus error instead of being an empty enum.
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
pub trait ChipInterface {
    type Mode: AddressMode + Copy;

    fn address(&self) -> Self::Mode;
}

pub trait Foo {
    fn can_foo(&self) -> bool {
        true
    }
}

/// I2C descriptor: just the address, 7-bit by default, 10-bit via `M = u16`.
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

impl<M: AddressMode + Copy> ChipInterface for I2cInterface<M> {
    type Mode = M;
    fn address(&self) -> M {
        self.address
    }
}

impl<M: AddressMode + Copy> Foo for I2cInterface<M> {}

/// `non_exhaustive`: construct via `Default` so fields can be added later.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct ChipConfig {
    pub oversampling: u8,
}

pub struct Chip<B, I: ChipInterface> {
    iface: I,
    config: ChipConfig,
    driver: Driver<B, I::Mode>,
}

impl<B, I> Chip<B, I>
where
    I: ChipInterface + Foo,
    B: I2c<I::Mode>,
{
    pub fn new(bus: B, iface: I, config: ChipConfig) -> Self {
        let _can_foo = iface.can_foo();
        let driver = Driver::new(bus, iface.address());
        Self {
            iface,
            config,
            driver,
        }
    }

    pub fn config(&self) -> &ChipConfig {
        &self.config
    }

    /// Fetch the latest reading from the internal module.
    ///
    /// # Errors
    ///
    /// Returns a [`DeviceError`]
    pub fn rtc_now(&mut self) -> Result<ClockData, DeviceError<B::Error>>
    where
        I: ChipInterface<Mode = SevenBitAddress>,
        B: I2c<SevenBitAddress>,
    {
        let mut data = ClockData::default();

        data.now(&mut self.driver)?;

        Ok(data)
    }

    /// Update the internal module.
    ///
    /// # Errors
    ///
    /// Returns a [`DeviceError`]
    pub fn rtc_set_datetime(&mut self, data: &ClockData) -> Result<(), DeviceError<B::Error>>
    where
        I: ChipInterface<Mode = SevenBitAddress>,
        B: I2c<SevenBitAddress>,
    {
        data.set_datetime(&mut self.driver)?;

        Ok(())
    }

    /// PLACEHOLDER register: replace with a real one from the datasheet.
    pub fn chip_id(&mut self) -> Result<u8, DeviceError<B::Error>> {
        let mut b = [0u8];
        self.driver.read_reg(0x0F, &mut b)?; // DriverError -> PublicError via From
        Ok(b[0])
    }

    /// Give the bus and interface back to the caller.
    pub fn release(self) -> (B, I) {
        (self.driver.release(), self.iface)
    }
}

// ---- Convenience constructors (callers rarely name I2cInterface) ----

/// 7-bit, default address.
impl<B: I2c> Chip<B, I2cInterface<SevenBitAddress>> {
    pub fn new_i2c(bus: B, config: ChipConfig) -> Self {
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
impl<B, M> Chip<B, I2cInterface<M>>
where
    M: AddressMode + Copy,
    B: I2c<M>,
{
    pub fn new_i2c_with_address(bus: B, address: M, config: ChipConfig) -> Self {
        Self::new(bus, I2cInterface::new(address), config)
    }
}

/// 10-bit shortcut; requires a bus implementing `I2c<TenBitAddress>`.
impl<B: I2c<TenBitAddress>> Chip<B, I2cInterface<TenBitAddress>> {
    pub fn new_i2c_10bit(bus: B, address: TenBitAddress, config: ChipConfig) -> Self {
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

        let mut chip = Chip::new_i2c(bus, ChipConfig::default());
        assert_eq!(chip.chip_id().unwrap(), 0x60);

        let mut bus = chip.driver.release();
        bus.done()
    }
}
