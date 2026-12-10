use crate::log::ReadingFormatter;
use core::fmt::Debug;

/// Holds the clock data.
#[derive(Debug, Copy, Clone, Default)]
pub struct DeviceClockData {
    /// Hundredths of a second, 0-99. Read-only on the chip: `set_datetime` ignores it.
    pub hundredths: u8,
    /// Seconds, 0-59.
    pub seconds: u8,
    /// Minutes, 0-59.
    pub minutes: u8,
    /// Hours, 0-23.
    pub hours: u8,
    /// Weekday.
    pub weekday: Weekday,
    /// Day of the month, 1-31.
    pub date: u8,
    /// Month, 1-12.
    pub month: u8,
    /// Year within 2000-2099, as 0-99.
    pub year: u8,
}

impl DeviceClockData {
    /// Creates a [`DeviceClockData`].
    #[must_use]
    pub fn new() -> DeviceClockData {
        DeviceClockData {
            ..Default::default()
        }
    }

    pub fn from_datetime(
        hours: u8,
        minutes: u8,
        seconds: u8,
        date: u8,
        month: u8,
        year: u8,
        weekday: Weekday,
    ) -> Self {
        Self {
            hundredths: 0,
            seconds,
            minutes,
            hours,
            weekday,
            date,
            month,
            year,
        }
    }

    /// Hundredths.
    #[must_use]
    pub fn hundredths(&self) -> u8 {
        self.hundredths
    }

    /// Seconds.
    #[must_use]
    pub fn seconds(&self) -> u8 {
        self.seconds
    }

    /// Minutes.
    #[must_use]
    pub fn minutes(&self) -> u8 {
        self.minutes
    }

    /// Hours.
    #[must_use]
    pub fn hours(&self) -> u8 {
        self.hours
    }

    /// Weekday.
    #[must_use]
    pub fn weekday(&self) -> Weekday {
        self.weekday
    }

    /// Day. The internal module refers to this as "date".
    #[must_use]
    pub fn date(&self) -> u8 {
        self.date
    }

    /// Month.
    #[must_use]
    pub fn month(&self) -> u8 {
        self.month
    }

    /// Year, 0-99 (meaning 2000-2099).
    #[must_use]
    pub fn year(&self) -> u8 {
        self.year
    }

    /// Full four-digit year, 2000-2099.
    #[must_use]
    pub fn full_year(&self) -> u16 {
        CurrentYear::MIN + u16::from(self.year)
    }
}

/// A year the chip can store: 2000-2099, the range its leap-year logic supports (manual p.13-14).
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub struct CurrentYear(u8);

impl CurrentYear {
    /// First year the chip handles.
    pub const MIN: u16 = 2000;
    /// Last year the chip handles.
    pub const MAX: u16 = 2099;

    /// Two-digit year as stored in the chip's Year register, 0-99.
    #[must_use]
    pub const fn value(&self) -> u8 {
        self.0
    }

    /// Full four-digit year.
    #[must_use]
    pub const fn full(&self) -> u16 {
        Self::MIN + self.0 as u16
    }
}

/// Fails, returning the input, for years outside 2000-2099.
impl TryFrom<u16> for CurrentYear {
    type Error = u16;

    fn try_from(year: u16) -> Result<Self, Self::Error> {
        if (Self::MIN..=Self::MAX).contains(&year) {
            Ok(Self((year - Self::MIN) as u8))
        } else {
            Err(year)
        }
    }
}

#[cfg(feature = "defmt")]
impl defmt::Format for ReadingFormatter {
    fn format(&self, fmt: defmt::Formatter) {
        self.with_parts(|p| {
            defmt::write!(
                fmt,
                "{}:{}:{}, {}, {} {} {}",
                p.hours,
                p.minutes,
                p.seconds,
                p.weekday,
                p.day,
                p.month,
                p.year,
            );
        });
    }
}

impl core::fmt::Display for ReadingFormatter {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.with_parts(|p| {
            write!(
                f,
                "{}:{}:{}, {}, {} {} {}",
                p.hours, p.minutes, p.seconds, p.weekday, p.day, p.month, p.year,
            )
        })
    }
}

// Optional: so `{:?}` works with rprintln!/log too.
impl core::fmt::Debug for ReadingFormatter {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(self, f)
    }
}

/// Weekday register value: one bit per day, Sunday = bit 0 through Saturday = bit 6.
#[repr(u8)]
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub enum Weekday {
    #[default]
    /// Sunday
    Sunday = 1,
    /// Monday
    Monday = 2,
    /// Tuesday
    Tuesday = 4,
    /// Wednesday
    Wednesday = 8,
    /// Thursday
    Thursday = 16,
    /// Friday
    Friday = 32,
    /// Saturday
    Saturday = 64,
}

/// Fails, returning the byte, unless exactly one of bits 0-6 is set.
impl TryFrom<u8> for Weekday {
    type Error = u8;

    // Decode a raw weekday register byte, rejecting zero or multiple bits.
    fn try_from(val: u8) -> Result<Self, Self::Error> {
        match val {
            1 => Ok(Self::Sunday),
            2 => Ok(Self::Monday),
            4 => Ok(Self::Tuesday),
            8 => Ok(Self::Wednesday),
            16 => Ok(Self::Thursday),
            32 => Ok(Self::Friday),
            64 => Ok(Self::Saturday),
            other => Err(other),
        }
    }
}

impl Weekday {
    /// Map a Sunday-based 0-6 day number (e.g. jiff's `to_sunday_zero_offset`) to a weekday.
    #[must_use]
    // Convert a 0-6 day index to its single-bit weekday.
    pub fn from_sunday_zero_offset(n: u8) -> Option<Self> {
        if n > 6 {
            return None;
        }
        Self::try_from(1u8 << n).ok()
    }

    /// Full English name of the day.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Sunday => "Sunday",
            Self::Monday => "Monday",
            Self::Tuesday => "Tuesday",
            Self::Wednesday => "Wednesday",
            Self::Thursday => "Thursday",
            Self::Friday => "Friday",
            Self::Saturday => "Saturday",
        }
    }
}

impl core::fmt::Display for Weekday {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.pad(self.as_str())
    }
}

#[cfg(feature = "defmt")]
impl defmt::Format for Weekday {
    fn format(&self, fmt: defmt::Formatter) {
        defmt::write!(fmt, "{}", self.as_str());
    }
}

/// Enumerated type values for the month register.
#[repr(u8)]
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub enum Month {
    #[default]
    /// January
    January = 1,
    /// February
    February = 2,
    /// March
    March = 3,
    /// April
    April = 4,
    /// May
    May = 5,
    /// June
    June = 6,
    /// July
    July = 7,
    /// August
    August = 8,
    /// September
    September = 9,
    /// October
    October = 10,
    /// November
    November = 11,
    /// December
    December = 12,
}

impl From<u8> for Month {
    /// Converts 1..=12 to the matching month; any other value falls back to January.
    fn from(val: u8) -> Self {
        match val {
            2 => Self::February,
            3 => Self::March,
            4 => Self::April,
            5 => Self::May,
            6 => Self::June,
            7 => Self::July,
            8 => Self::August,
            9 => Self::September,
            10 => Self::October,
            11 => Self::November,
            12 => Self::December,
            _ => Self::January, // 1 and anything out of range
        }
    }
}

impl Month {
    /// Full English name of the month.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::January => "January",
            Self::February => "February",
            Self::March => "March",
            Self::April => "April",
            Self::May => "May",
            Self::June => "June",
            Self::July => "July",
            Self::August => "August",
            Self::September => "September",
            Self::October => "October",
            Self::November => "November",
            Self::December => "December",
        }
    }

    /// Three-letter abbreviation.
    #[must_use]
    pub const fn short(&self) -> &'static str {
        match self {
            Self::January => "Jan",
            Self::February => "Feb",
            Self::March => "Mar",
            Self::April => "Apr",
            Self::May => "May",
            Self::June => "Jun",
            Self::July => "Jul",
            Self::August => "Aug",
            Self::September => "Sep",
            Self::October => "Oct",
            Self::November => "Nov",
            Self::December => "Dec",
        }
    }
}

impl core::fmt::Display for Month {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // `pad` honours width/alignment, e.g. `{:>10}`.
        f.pad(self.as_str())
    }
}

#[cfg(feature = "defmt")]
impl defmt::Format for Month {
    fn format(&self, fmt: defmt::Formatter) {
        defmt::write!(fmt, "{}", self.as_str());
    }
}

impl Default for DateTimeBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Creates a [`DateTimeBuilder`] to set the time.
#[derive(Debug)]
pub struct DateTimeBuilder {
    hours: u8,
    minutes: u8,
    seconds: u8,
    date: u8,
    weekday: Weekday,
    month: Month,
    year: CurrentYear,
}

impl DateTimeBuilder {
    /// Creates a new [`DateTimeBuilder`] at 2000-01-01 00:00:00, a Saturday: the first date the chip supports.
    #[must_use]
    pub fn new() -> Self {
        Self {
            hours: 0,
            minutes: 0,
            seconds: 0,
            date: 1,
            weekday: Weekday::Saturday,
            month: Month::January,
            year: CurrentYear::default(),
        }
    }

    /// Set the hours.
    #[must_use]
    pub fn hours(mut self, value: u8) -> Self {
        self.hours = value;
        self
    }

    /// Set the minutes.
    #[must_use]
    pub fn minutes(mut self, value: u8) -> Self {
        self.minutes = value;
        self
    }

    /// Set the seconds.
    #[must_use]
    pub fn seconds(mut self, value: u8) -> Self {
        self.seconds = value;
        self
    }

    /// Set the date.
    #[must_use]
    pub fn date(mut self, value: u8) -> Self {
        self.date = value;
        self
    }

    /// Set the weekday.
    #[must_use]
    pub fn weekday(mut self, value: Weekday) -> Self {
        self.weekday = value;
        self
    }

    /// Set the month.
    #[must_use]
    pub fn month(mut self, value: Month) -> Self {
        self.month = value;
        self
    }

    /// Set the year.
    #[must_use]
    pub fn year(mut self, value: CurrentYear) -> Self {
        self.year = value;
        self
    }

    /// Build the time.
    #[must_use]
    pub fn build(self) -> DeviceClockData {
        let data = DeviceClockData {
            hours: self.hours,
            minutes: self.minutes,
            seconds: self.seconds,
            weekday: self.weekday,
            date: self.date,
            month: self.month as u8,
            year: self.year.value(),
            ..Default::default()
        };

        data
    }
}

#[allow(dead_code)]
pub mod misc {
    pub fn bcd_to_dec(value: u8) -> u8 {
        ((value / 0x10) * 10) + (value % 0x10)
    }

    pub fn dec_to_bcd(value: u8) -> u8 {
        ((value / 10) * 0x10) + (value % 10)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        // Every value the chip can hold survives BCD encode then decode.
        fn bcd_round_trip() {
            for v in 0..=99u8 {
                assert_eq!(bcd_to_dec(dec_to_bcd(v)), v);
            }
            assert_eq!(dec_to_bcd(59), 0x59);
        }
    }
}
