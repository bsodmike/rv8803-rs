use crate::formatter::ByteMutWriter;
use crate::models::CurrentYear;

use core::fmt::Write;

pub fn left_pad<'a>(buf: &'a mut ByteMutWriter<'_>, value: u8) -> &'a str {
    buf.clear();
    // ByteMutWriter truncates rather than erroring, so the result carries no information.
    let _ = write!(buf, "{}{}", common_padding(value), value);

    buf.as_str()
}

/// Renders the chip's 0-99 year as 2000-2099, the only century it supports.
pub fn pad_year<'a>(buf: &'a mut ByteMutWriter<'_>, value: u8) -> &'a str {
    buf.clear();
    // ByteMutWriter truncates rather than erroring, so the result carries no information.
    let _ = write!(buf, "{}", CurrentYear::MIN + u16::from(value));

    buf.as_str()
}

pub fn common_padding<'a>(value: u8) -> &'a str {
    if value < 10 { "0" } else { "" }
}
