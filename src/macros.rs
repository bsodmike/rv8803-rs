// Both backends
#[cfg(all(feature = "defmt", feature = "rtt-target"))]
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {{
        $crate::__defmt::info!($($arg)*);
        $crate::__rtt_target::rprintln!("[INFO] {}", ::core::format_args!($($arg)*));
    }};
}

// defmt only
#[cfg(all(feature = "defmt", not(feature = "rtt-target")))]
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {{
        $crate::__defmt::info!($($arg)*);
    }};
}

// rtt-target only
#[cfg(all(feature = "rtt-target", not(feature = "defmt")))]
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {{
        $crate::__rtt_target::rprintln!("[INFO] {}", ::core::format_args!($($arg)*));
    }};
}

// Neither
#[cfg(not(any(feature = "defmt", feature = "rtt-target")))]
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {{}};
}
