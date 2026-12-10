use super::registers::{
    CONTROL_RESET, CONTROL_WRITABLE, ClockRegisters, FLAG_V1F, FLAG_V2F, Register,
};
use crate::error::ClockError;
use crate::internal::RegisterAccess;
use crate::models::DeviceClockData;
use crate::models::misc::dec_to_bcd;

pub(crate) trait Updatable {
    /// Set the date and time.
    ///
    /// # Errors
    ///
    /// Returns an error if a field is out of range, or a register read or write fails.
    fn set_datetime<R: RegisterAccess>(&self, access: &mut R) -> Result<(), R::Error>;
}

/// Set the time with the manual's RESET procedure (p.42), then clear V1F/V2F.
impl Updatable for DeviceClockData {
    fn set_datetime<R: RegisterAccess>(&self, access: &mut R) -> Result<(), R::Error> {
        validate(self)?;

        let mut cr = ClockRegisters;

        let ctrl = cr.read_register(access, Register::Control)? & CONTROL_WRITABLE;
        cr.write_register(access, Register::Control, ctrl | CONTROL_RESET)?;

        // Seconds..Year; 100th Seconds is read-only and was cleared by RESET.
        let block = [
            dec_to_bcd(self.seconds),
            dec_to_bcd(self.minutes),
            dec_to_bcd(self.hours),
            self.weekday as u8,
            dec_to_bcd(self.date),
            dec_to_bcd(self.month),
            dec_to_bcd(self.year),
        ];
        let written = cr.write_block(access, Register::Seconds, &block);

        // Release RESET even if the write failed, so the clock is not left stopped.
        let released = cr.write_register(access, Register::Control, ctrl & !CONTROL_RESET);
        written?;
        released?;

        let flags = cr.read_register(access, Register::Flag)?;
        cr.write_register(access, Register::Flag, flags & !(FLAG_V1F | FLAG_V2F))?;

        Ok(())
    }
}

/// Reject values outside the ranges in manual p.12-14 before touching the bus.
fn validate(d: &DeviceClockData) -> Result<(), ClockError> {
    let ok = d.seconds <= 59
        && d.minutes <= 59
        && d.hours <= 23
        && (1..=31).contains(&d.date)
        && (1..=12).contains(&d.month)
        && d.year <= 99;

    if ok {
        Ok(())
    } else {
        Err(ClockError::InvalidValue)
    }
}
