#![allow(unused_macros)]

// Logging hooks kept for future use; nothing calls them yet.

// Both backends
#[cfg(all(feature = "defmt", feature = "rtt-target"))]
macro_rules! log_info {
    ($($arg:tt)*) => {{
        $crate::__defmt::info!($($arg)*);
        $crate::__rtt_target::rprintln!("[INFO] {}", ::core::format_args!($($arg)*));
    }};
}

// defmt only
#[cfg(all(feature = "defmt", not(feature = "rtt-target")))]
macro_rules! log_info {
    ($($arg:tt)*) => {{
        $crate::__defmt::info!($($arg)*);
    }};
}

#[cfg(all(feature = "defmt", not(feature = "rtt-target")))]
macro_rules! log_warn {
    ($($arg:tt)*) => {{
        $crate::__defmt::warn!($($arg)*);
    }};
}

#[cfg(all(feature = "defmt", not(feature = "rtt-target")))]
macro_rules! log_error {
    ($($arg:tt)*) => {{
        $crate::__defmt::error!($($arg)*);
    }};
}

// rtt-target only
#[cfg(all(feature = "rtt-target", not(feature = "defmt")))]
macro_rules! log_info {
    ($($arg:tt)*) => {{
        $crate::__rtt_target::rprintln!("[INFO] {}", ::core::format_args!($($arg)*));
    }};
}

// Neither
#[cfg(not(any(feature = "defmt", feature = "rtt-target")))]
macro_rules! log_info {
    ($($arg:tt)*) => {{}};
}
