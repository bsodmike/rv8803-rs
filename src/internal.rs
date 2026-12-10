use crate::error::{ClockError, DriverError};
use crate::internal::{address::SlaveAddress, registers as ClockRegisters};

use embedded_hal::i2c::{AddressMode, I2c, SevenBitAddress};

pub mod address;
pub mod registers;

/// Used to fetch latest readings.
pub mod now;
/// Used to update the internal clock.
pub mod update;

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
{
    /// Creates a new driver from an I2C peripheral.
    pub fn new(i2c: I2C, addr: M) -> Self {
        Driver { addr, i2c }
    }

    /// Write `reg`, then read `buf.len()` bytes back; the chip auto-increments the address.
    pub(crate) fn read_reg(
        &mut self,
        reg: u8,
        buf: &mut [u8],
    ) -> Result<(), DriverError<I2C::Error>> {
        self.i2c
            .write_read(self.addr, &[reg], buf)
            .map_err(DriverError::I2c)
    }

    /// Write a single byte to `reg`.
    pub(crate) fn write_reg(&mut self, reg: u8, val: u8) -> Result<(), DriverError<I2C::Error>> {
        self.i2c
            .write(self.addr, &[reg, val])
            .map_err(DriverError::I2c)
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

/// Most data bytes `write_registers` sends in one transaction.
pub(crate) const MAX_BURST_WRITE: usize = 8;

pub(crate) trait RegisterAccess {
    type Error: From<ClockError>;

    fn read_register(&mut self, reg: u8) -> Result<u8, Self::Error>;

    fn write_register(&mut self, reg: u8, value: u8) -> Result<(), Self::Error>;

    /// Read `buf.len()` consecutive registers starting at `start`, in one transaction.
    fn read_registers(&mut self, start: u8, buf: &mut [u8]) -> Result<(), Self::Error>;

    /// Write up to [`MAX_BURST_WRITE`] consecutive registers starting at `start`, in one transaction.
    fn write_registers(&mut self, start: u8, data: &[u8]) -> Result<(), Self::Error>;
}

impl<I2C, M> RegisterAccess for Driver<I2C, M>
where
    M: AddressMode + Copy,
    I2C: I2c<M>,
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

    // Burst read using the chip's register auto-increment.
    fn read_registers(&mut self, start: u8, buf: &mut [u8]) -> Result<(), Self::Error> {
        self.read_reg(start, buf)
    }

    // Burst write of the start address followed by the data bytes.
    fn write_registers(&mut self, start: u8, data: &[u8]) -> Result<(), Self::Error> {
        if data.len() > MAX_BURST_WRITE {
            return Err(ClockError::InvalidValue.into());
        }

        let mut frame = [0u8; MAX_BURST_WRITE + 1];
        frame[0] = start;
        frame[1..=data.len()].copy_from_slice(data);

        self.i2c
            .write(self.addr, &frame[..=data.len()])
            .map_err(DriverError::I2c)
    }
}
