use crate::error::DriverError;
use crate::internal::{address::SlaveAddress, registers as ClockRegisters};
use crate::models::DeviceClockData;

use crate::internal::registers::Register;
use embedded_hal::i2c::{AddressMode, I2c, SevenBitAddress};

pub mod address;
pub mod registers;

/// Used to fetch latest readings.
pub mod now;
/// Used to update the internal clock.
pub mod update;

/// Trait to specify addressing mode.
pub trait InternalAddressingMode {
    /// The addressing mode.
    type Mode;
}

impl InternalAddressingMode for SevenBitAddress {
    type Mode = SevenBitAddress;
}

/// Driver for the `rv8803` internal chip.
///
/// # Registers
///
/// Refer Page 15: <https://www.microcrystal.com/fileadmin/Media/Products/RTC/App.Manual/RV-8803-C7_App-Manual.pdf>
pub struct Driver<I2C, M> {
    addr: M,
    i2c: I2C,
}

impl<I2C, M> Driver<I2C, M>
where
    M: AddressMode + Copy,
    I2C: I2c<M>,
    I2C::Error: Into<DriverError<I2C::Error>>,
{
    /// Creates a new driver from an I2C peripheral.
    pub fn new(i2c: I2C, addr: M) -> Self {
        Driver { addr, i2c }
    }

    // PLACEHOLDER: generic register read, not tied to a verified RV-8803
    // register map. Used for plumbing/testing only (e.g. `Chip::chip_id`).
    // TODO: replace with real register accessors once the datasheet is checked.
    /// Write `reg`, then read `buf.len()` bytes back.
    pub(crate) fn read_reg(
        &mut self,
        reg: u8,
        buf: &mut [u8],
    ) -> Result<(), DriverError<I2C::Error>> {
        self.i2c.write_read(self.addr, &[reg], buf)?; // blanket From<E> for DriverError<E>
        Ok(())
    }

    // PLACEHOLDER: generic single-byte register write, same caveat as
    // `read_reg`. Nothing calls it yet.
    // TODO: replace or remove once real register writes are defined.
    /// Optional: the matching write.
    pub(crate) fn write_reg(&mut self, reg: u8, val: u8) -> Result<(), DriverError<I2C::Error>> {
        self.i2c.write(self.addr, &[reg, val])?;
        Ok(())
    }

    // FIXME: Change I2C address
    // pub fn set_address(&mut self, addr: SlaveAddress) -> u8 {
    //     self.addr = addr.into();
    //     self.addr
    // }

    /// release resources
    pub(crate) fn release(self) -> I2C {
        self.i2c
    }
}

/// 7-bit only: anything that hands `self.addr` to the RTC chip code
impl<I2C> Driver<I2C, SevenBitAddress>
where
    I2C: I2c<SevenBitAddress>,
{
    /// Uses the chip's default address.
    pub(crate) fn with_default_address(i2c: I2C) -> Self {
        Driver {
            addr: SlaveAddress::Default.into(), // must produce a u8
            i2c,
        }
    }
}

// Needed so Chip can build its interface descriptor from the driver
impl<I2C, M> Driver<I2C, M>
where
    M: AddressMode + Copy,
{
    pub(crate) fn address(&self) -> M {
        self.addr
    }
}

// RegisterAccess

pub(crate) trait RegisterAccess {
    type Error;

    fn read_register(&mut self, reg: u8) -> Result<u8, Self::Error>;

    fn write_register(&mut self, reg: u8, value: u8) -> Result<(), Self::Error>;
}

impl<I2C, M> RegisterAccess for Driver<I2C, M>
where
    M: AddressMode + Copy,
    I2C: I2c<M>,
    I2C::Error: Into<DriverError<I2C::Error>>,
{
    type Error = DriverError<I2C::Error>;

    fn read_register(&mut self, reg: u8) -> Result<u8, Self::Error> {
        let mut data = [0u8];

        self.read_reg(reg, &mut data)?;

        Ok(data[0])
    }

    fn write_register(&mut self, reg: u8, value: u8) -> Result<(), Self::Error> {
        self.write_reg(reg, value)
    }
}
