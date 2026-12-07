use crate::error::DriverError;
use crate::internal::ClockRegisters::ClockRegisters;
use crate::internal::RegisterAccess;
use crate::internal::registers::Register;
use crate::models::DeviceClockData;
use crate::models::misc::bcd_to_dec;
use core::fmt::Debug;
use embedded_hal::i2c::{I2c, SevenBitAddress};

/// Trait to read from I2C periph
pub trait Readable: Debug + Copy + Clone {
    /// Fetch the latest date and time.
    ///
    /// # Errors
    ///
    /// Returns a [`DriverError`]
    fn now<R: RegisterAccess>(&mut self, access: &mut R) -> Result<(), R::Error>;
}

impl Readable for DeviceClockData {
    fn now<R: RegisterAccess>(&mut self, access: &mut R) -> Result<(), R::Error> {
        let mut cregs = ClockRegisters;

        self.hundredths = bcd_to_dec(cregs.read_register(access, Register::Hundredths)?);

        self.seconds = bcd_to_dec(cregs.read_register(access, Register::Seconds)?);

        self.minutes = bcd_to_dec(cregs.read_register(access, Register::Minutes)?);

        self.hours = bcd_to_dec(cregs.read_register(access, Register::Hours)?);

        self.date = bcd_to_dec(cregs.read_register(access, Register::Date)?);

        self.month = bcd_to_dec(cregs.read_register(access, Register::Month)?);

        self.year = bcd_to_dec(cregs.read_register(access, Register::Year)?);

        self.weekday = cregs.read_register(access, Register::Weekday)?;

        Ok(())
    }
}
