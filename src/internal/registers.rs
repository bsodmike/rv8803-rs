use crate::error::DriverError;
use crate::internal::RegisterAccess;
use core::fmt::Debug;
use embedded_hal::i2c::{I2c, SevenBitAddress};

/// Mapping of all the registers used to operate the RTC module
#[derive(Clone, Copy)]
#[allow(clippy::doc_markdown)]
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
    /// ControlReset
    ControlReset = 0,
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

#[derive(Debug, Copy, Clone, Default)]
#[allow(clippy::module_name_repetitions)]
pub struct ClockRegisters;

pub fn new() -> ClockRegisters {
    ClockRegisters
}

impl ClockRegisters {
    /// Write a single bit to the specified register
    pub fn write_bit<R: RegisterAccess>(
        &mut self,
        access: &mut R,
        reg_addr: u8,
        bit_addr: u8,
        bit_to_write: bool,
    ) -> Result<bool, R::Error> {
        let mut value = self.read_register_by_addr(access, reg_addr)?;

        value &= !(1 << bit_addr);
        value |= u8::from(bit_to_write) << bit_addr;

        self.write_register_by_addr(access, reg_addr, value)?;

        Ok(true)
    }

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

    pub fn read_register_by_addr<R: RegisterAccess>(
        &mut self,
        access: &mut R,
        address: u8,
    ) -> Result<u8, R::Error> {
        access.read_register(address)
    }
    pub fn write_register_by_addr<R: RegisterAccess>(
        &mut self,
        access: &mut R,
        address: u8,
        byte: u8,
    ) -> Result<(), R::Error> {
        access.write_register(address, byte)
    }
}
