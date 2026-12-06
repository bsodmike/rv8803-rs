use super::registers::ClockRegisters;
use crate::internal::RegisterAccess;
use crate::{ClockData, error::DriverError, internal::registers::Register};
use core::fmt::Debug;
use embedded_hal::i2c::{I2c, SevenBitAddress};

pub(crate) trait Updatable {
    /// Set the date and time.
    ///
    /// # Errors
    ///
    /// Returns an error if a register read or write fails.
    fn set_datetime<R: RegisterAccess>(&self, access: &mut R) -> Result<(), R::Error>;
}

impl Updatable for ClockData {
    fn set_datetime<R: RegisterAccess>(&self, access: &mut R) -> Result<(), R::Error> {
        use crate::models::misc::dec_to_bcd;

        let mut cr = ClockRegisters;

        // Stored as BCD values.
        cr.write_register(access, Register::Hours, dec_to_bcd(self.hours()))?;

        cr.write_register(access, Register::Minutes, dec_to_bcd(self.minutes()))?;

        cr.write_register(access, Register::Seconds, dec_to_bcd(self.seconds()))?;

        cr.write_register(access, Register::Date, dec_to_bcd(self.date()))?;

        cr.write_register(access, Register::Month, dec_to_bcd(self.month()))?;

        cr.write_register(access, Register::Year, dec_to_bcd(self.year()))?;

        // Weekday is stored as a single-bit value.
        cr.write_register(access, Register::Weekday, self.weekday())?;

        // Clear RESET bit in the Control register.
        cr.write_bit(
            access,
            Register::Control.address(),
            Register::ControlReset.address(),
            false,
        )?;

        Ok(())
    }
}
