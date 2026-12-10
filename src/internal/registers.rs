use crate::internal::RegisterAccess;

use core::fmt::Debug;

/// Mapping of all the registers used to operate the RTC module
#[derive(Clone, Copy)]
#[allow(dead_code, clippy::doc_markdown)]
pub enum Register {
    /// RAM
    Ram = 0x07,
    /// Minutes Alarm
    MinutesAlarm = 0x08,
    /// HoursAlarm
    HoursAlarm = 0x09,
    /// Hundredths
    Hundredths = 0x10,
    /// Seconds
    Seconds = 0x11,
    /// Minutes
    Minutes = 0x12,
    /// Hours
    Hours = 0x13,
    /// Weekday
    Weekday = 0x14,
    /// Date
    Date = 0x15,
    /// Month
    Month = 0x16,
    /// Year
    Year = 0x17,
    /// Extension Register
    Extension = 0x1D,
    /// Flag Register
    Flag = 0x1E,
    /// Control Register
    Control = 0x1F,
    /// Offset
    Offset = 0x2C,
    /// Event Control
    Event = 0x2F,
}

impl Register {
    /// Read address value, returns as [`u8`]
    pub fn address(self) -> u8 {
        self as u8
    }
}

/// Control register: RESET holds the prescaler and clears 100th Seconds (manual p.20).
pub const CONTROL_RESET: u8 = 1 << 0;
/// Control register bits 7:6 are reserved and must be written as 0 (manual p.20).
pub const CONTROL_WRITABLE: u8 = 0x3F;
/// Flag register: voltage dropped below VLOW1, temperature compensation stopped (manual p.19).
pub const FLAG_V1F: u8 = 1 << 0;
/// Flag register: voltage dropped below VLOW2 or power-on, time data invalid (manual p.19).
pub const FLAG_V2F: u8 = 1 << 1;

#[derive(Debug, Copy, Clone, Default)]
#[allow(clippy::module_name_repetitions)]
pub struct ClockRegisters;

impl ClockRegisters {
    pub fn read_register<R: RegisterAccess>(
        &mut self,
        access: &mut R,
        register: Register,
    ) -> Result<u8, R::Error> {
        access.read_register(register.address())
    }

    pub fn write_register<R: RegisterAccess>(
        &mut self,
        access: &mut R,
        register: Register,
        byte: u8,
    ) -> Result<(), R::Error> {
        access.write_register(register.address(), byte)
    }

    // Burst read of consecutive registers starting at `start`.
    pub fn read_block<R: RegisterAccess>(
        &mut self,
        access: &mut R,
        start: Register,
        buf: &mut [u8],
    ) -> Result<(), R::Error> {
        access.read_registers(start.address(), buf)
    }

    // Burst write of consecutive registers starting at `start`.
    pub fn write_block<R: RegisterAccess>(
        &mut self,
        access: &mut R,
        start: Register,
        data: &[u8],
    ) -> Result<(), R::Error> {
        access.write_registers(start.address(), data)
    }
}
