use embedded_hal::i2c::{AddressMode, I2c, SevenBitAddress, TenBitAddress};

pub trait ChipInterface {
    type Error;

    fn read_reg(&mut self, reg: u8, buf: &mut [u8]) -> Result<(), Self::Error>;
    fn write_reg(&mut self, reg: u8, val: u8) -> Result<(), Self::Error>;
}

// Library-provided: wraps the user's bus plus the address.
pub struct I2cInterface<I2C, M: AddressMode = SevenBitAddress> {
    i2c: I2C,
    address: M,
}

impl<I2C, M> I2cInterface<I2C, M>
where
    M: AddressMode + Copy,
    I2C: I2c<M>,
{
    pub fn new(i2c: I2C, address: M) -> Self {
        Self { i2c, address }
    }

    /// Give the bus back to the caller.
    pub fn release(self) -> I2C {
        self.i2c
    }
}

impl<I2C, M> ChipInterface for I2cInterface<I2C, M>
where
    M: AddressMode + Copy,
    I2C: I2c<M>,
{
    type Error = I2C::Error;

    fn read_reg(&mut self, reg: u8, buf: &mut [u8]) -> Result<(), Self::Error> {
        self.i2c.write_read(self.address, &[reg], buf)
    }

    fn write_reg(&mut self, reg: u8, val: u8) -> Result<(), Self::Error> {
        self.i2c.write(self.address, &[reg, val])
    }
}

/// `non_exhaustive` lets you add fields later without a breaking change.
/// Outside the crate it must be built via `Default` (or a builder).
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct ChipConfig {
    pub oversampling: u8,
}

pub struct Chip<I> {
    iface: I,
    config: ChipConfig,
}

impl<I: ChipInterface> Chip<I> {
    pub fn new(iface: I, config: ChipConfig) -> Self {
        Self { iface, config }
    }

    pub fn config(&self) -> &ChipConfig {
        &self.config
    }

    pub fn chip_id(&mut self) -> Result<u8, I::Error> {
        let mut b = [0u8];
        self.iface.read_reg(0xD0, &mut b)?;
        Ok(b[0])
    }

    /// Give the interface back to the caller.
    pub fn release(self) -> I {
        self.iface
    }
}

// Convenience so most users never name the interface type
impl<I2C: I2c> Chip<I2cInterface<I2C>> {
    pub fn new_i2c(i2c: I2C, address: u8, config: ChipConfig) -> Self {
        Self::new(I2cInterface::new(i2c, address), config)
    }
}

impl<I2C: I2c<TenBitAddress>> Chip<I2cInterface<I2C, TenBitAddress>> {
    pub fn new_i2c_10bit(i2c: I2C, address: TenBitAddress, config: ChipConfig) -> Self {
        Self::new(I2cInterface::new(i2c, address), config)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use std::vec;

    use super::*;
    use embedded_hal_mock::eh1::i2c::{Mock, Transaction};

    #[test]
    fn reads_chip_id() {
        let expectations = [Transaction::write_read(0x76, vec![0xD0], vec![0x60])];
        let bus = Mock::new(&expectations);

        let mut chip = Chip::new_i2c(bus, 0x76, ChipConfig::default());
        assert_eq!(chip.chip_id().unwrap(), 0x60);

        chip.release().release().done(); // verify all expectations were consumed
    }
}
