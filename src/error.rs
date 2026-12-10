/// Driver error.
#[derive(Debug)]
#[allow(clippy::module_name_repetitions)]
pub enum DriverError<E> {
    /// I2C bus error
    I2c(E),
    /// A clock field is out of range for the chip.
    InvalidValue,
    /// The chip reports its time data as invalid (V2F set, or a corrupt register).
    TimeInvalid,
}

/// Bus-independent failures raised by the clock logic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ClockError {
    InvalidValue,
    TimeInvalid,
}

/// Lift a bus-independent clock error into the driver error.
impl<E> From<ClockError> for DriverError<E> {
    fn from(e: ClockError) -> Self {
        match e {
            ClockError::InvalidValue => DriverError::InvalidValue,
            ClockError::TimeInvalid => DriverError::TimeInvalid,
        }
    }
}
