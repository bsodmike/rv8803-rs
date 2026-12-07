use crate::formatter::ByteMutWriter;
use crate::models::{Month, Weekday};
use crate::{DeviceClockData, models::Year};

mod padding;
use padding::*;

/// Pre-rendered pieces, borrowed from caller-owned buffers.
pub struct Parts<'a> {
    pub hours: &'a str,
    pub minutes: &'a str,
    pub seconds: &'a str,
    pub day: &'a str,
    pub year: &'a str,
    pub weekday: Weekday,
    pub month: Month,
}

/// Formatter for readings taken from the RTC clock.
#[derive(Copy, Clone, Default)]
pub struct ReadingFormatter {
    data: DeviceClockData,
    /// Current century
    century: Year,
}

impl ReadingFormatter {
    /// Creates a [`ReadingFormatter`]
    pub fn new(data: DeviceClockData) -> Self {
        Self {
            data,
            century: Year::default(),
        }
    }

    /// Set the century. This is mainly used for presentational purposes.
    pub fn set_century(&mut self, value: Year) {
        self.century = value
    }

    /// Get the clock data.
    pub fn data(&self) -> DeviceClockData {
        self.data
    }

    /// Get the century.
    pub fn century(&self) -> Year {
        self.century
    }

    pub fn with_parts<R>(&self, f: impl FnOnce(Parts<'_>) -> R) -> R {
        let data = self.data();

        let mut hb = [0u8; 2];
        let mut mb = [0u8; 2];
        let mut sb = [0u8; 2];
        let mut db = [0u8; 2];
        let mut yb = [0u8; 4];

        let mut hw = ByteMutWriter::new(&mut hb[..]);
        let mut mw = ByteMutWriter::new(&mut mb[..]);
        let mut sw = ByteMutWriter::new(&mut sb[..]);
        let mut dw = ByteMutWriter::new(&mut db[..]);
        let mut yw = ByteMutWriter::new(&mut yb[..]);

        let hours = left_pad(&mut hw, data.hours);
        let minutes = left_pad(&mut mw, data.minutes);
        let seconds = left_pad(&mut sw, data.seconds);
        let day = left_pad(&mut dw, data.date);
        let year = pad_year(&mut yw, data.year, self.century());

        f(Parts {
            hours,
            minutes,
            seconds,
            day,
            year,
            weekday: Weekday::from(data.weekday),
            month: Month::from(data.month),
        })
    }
}
