use crate::{formatter::ByteMutWriter, log::ReadingFormatter};
use core::fmt::{Debug, Write};

/// Holds the clock data.
#[derive(Debug, Copy, Clone, Default)]
pub struct DeviceClockData {
    /// Hundredths.
    pub hundredths: u8,
    /// Seconds.
    pub seconds: u8,
    /// Minutes.
    pub minutes: u8,
    /// Hours.
    pub hours: u8,
    /// Weekday.
    pub weekday: u8,
    /// Date.
    pub date: u8,
    /// Month.
    pub month: u8,
    /// Year.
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
        weekday: u8,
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
    pub fn weekday(&self) -> u8 {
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

    /// Year.
    #[must_use]
    pub fn year(&self) -> u8 {
        self.year
    }
}

/// Creates a tuple to hold the current year.
#[derive(Debug, Default)]
pub struct CurrentYear(u8);

impl CurrentYear {
    /// Provides the current year as a [`u8`].
    pub fn new(value: u16) -> Self {
        if value < 1970 {
            panic!("Year must be greater than 1970");
        }

        if value < 2000 {
            Self((value - 1900) as u8)
        } else {
            Self((value - 2000) as u8)
        }
    }

    pub const fn value(&self) -> u8 {
        self.0
    }
}

impl From<u8> for CurrentYear {
    fn from(value: u8) -> Self {
        Self(value)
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

/// Enumerated type values for the weekday register.
#[derive(Debug, Default)]
#[allow(dead_code)]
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

// FIXME this causes [defmt] to get stuck. Why?
// impl From<u8> for Weekday {
//     fn from(value: u8) -> Self {
//         Self::into(value.into())
//     }
// }

#[allow(dead_code)]
#[allow(clippy::match_same_arms)]
impl Weekday {
    /// Get variant from a provided value.
    #[must_use]
    pub fn from(val: u8) -> Self {
        match val {
            1 => Self::Sunday,
            2 => Self::Monday,
            4 => Self::Tuesday,
            8 => Self::Wednesday,
            16 => Self::Thursday,
            32 => Self::Friday,
            64 => Self::Saturday,
            _ => Self::Sunday,
        }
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
#[allow(dead_code)]
#[derive(Debug, Default)]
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

/// Enumerated type values for the year.
#[derive(Debug, Copy, Clone)]
#[allow(dead_code)]
pub enum Year {
    /// 20th Century Fox. Definitely, better times.
    TwentiethCentury(u8),
    /// Reality.
    TwentyFirstCentury(u8),
}

impl Default for Year {
    fn default() -> Self {
        Self::TwentyFirstCentury(20)
    }
}

/// Creates a [`DateTimeBuilder`] to set the time.
#[derive(Debug, Default)]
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
    /// Creates a new [`DateTimeBuilder`], defaulting to the UNIX epoch.
    #[must_use]
    pub fn new() -> Self {
        Self {
            hours: 0,
            minutes: 0,
            seconds: 0,
            date: 1,
            weekday: Weekday::Thursday,
            month: Month::January,
            year: CurrentYear::new(1970),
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
}
