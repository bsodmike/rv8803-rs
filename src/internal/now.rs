use crate::error::ClockError;
use crate::internal::ClockRegisters::{ClockRegisters, FLAG_V2F};
use crate::internal::RegisterAccess;
use crate::internal::registers::Register;
use crate::models::misc::bcd_to_dec;
use crate::models::{DeviceClockData, Weekday};

use core::fmt::Debug;

/// Registers 0x10 (100th Seconds) through 0x17 (Year).
const TIME_BLOCK_LEN: usize = 8;
const SECONDS_59: u8 = 0x59;

/// Trait to read from I2C periph
pub trait Readable: Debug + Copy + Clone {
    /// Fetch the latest date and time.
    ///
    /// # Errors
    ///
    /// Returns a [`DriverError`]
    fn now<R: RegisterAccess>(&mut self, access: &mut R) -> Result<(), R::Error>;
}

/// Read the time per manual p.41, refusing data the chip flags as invalid.
impl Readable for DeviceClockData {
    fn now<R: RegisterAccess>(&mut self, access: &mut R) -> Result<(), R::Error> {
        let mut cregs = ClockRegisters;

        if cregs.read_register(access, Register::Flag)? & FLAG_V2F != 0 {
            return Err(ClockError::TimeInvalid.into());
        }

        let mut block = [0u8; TIME_BLOCK_LEN];
        cregs.read_block(access, Register::Hundredths, &mut block)?;

        // Registers cannot be frozen; a read at :59 may straddle a tick, so confirm it.
        if block[1] & 0x7F == SECONDS_59 {
            let mut again = [0u8; TIME_BLOCK_LEN];
            cregs.read_block(access, Register::Hundredths, &mut again)?;
            if again[1] & 0x7F != SECONDS_59 {
                block = again;
            }
        }

        *self = decode(&block)?;

        Ok(())
    }
}

// Decode the 8-byte time block, masking the always-0 bits (manual p.12-14).
fn decode(b: &[u8; TIME_BLOCK_LEN]) -> Result<DeviceClockData, ClockError> {
    let weekday = Weekday::try_from(b[4] & 0x7F).map_err(|_| ClockError::TimeInvalid)?;

    Ok(DeviceClockData {
        hundredths: bcd_to_dec(b[0]),
        seconds: bcd_to_dec(b[1] & 0x7F),
        minutes: bcd_to_dec(b[2] & 0x7F),
        hours: bcd_to_dec(b[3] & 0x3F),
        weekday,
        date: bcd_to_dec(b[5] & 0x3F),
        month: bcd_to_dec(b[6] & 0x1F),
        year: bcd_to_dec(b[7]),
    })
}
