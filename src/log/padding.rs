use crate::formatter::ByteMutWriter;
use crate::models::Year;

use core::fmt::Write;

pub fn left_pad<'a>(buf: &'a mut ByteMutWriter<'_>, value: u8) -> &'a str {
    buf.clear();
    write!(buf, "{}{}", common_padding(value), value).unwrap();

    buf.as_str()
}

pub fn pad_year<'a>(buf: &'a mut ByteMutWriter<'_>, value: u8, century: Year) -> &'a str {
    buf.clear();

    match century {
        Year::TwentiethCentury(_) => write!(buf, "19{}{}", common_padding(value), value).unwrap(),
        Year::TwentyFirstCentury(_) => write!(buf, "20{}{}", common_padding(value), value).unwrap(),
    }

    buf.as_str()
}

pub fn common_padding<'a>(value: u8) -> &'a str {
    if value < 10 { "0" } else { "" }
}
