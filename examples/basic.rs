use embedded_hal::i2c::I2c;
use rv8803::public::chip::{Chip, ChipConfig, I2cInterface};

fn run<B: I2c>(bus: B)
where
    B::Error: std::fmt::Debug,
{
    // Convenience path: default address comes from the driver.
    let mut chip = Chip::new_i2c(bus, ChipConfig::default());
    // PLACEHOLDER register, see `chip_id`.
    println!("chip id: {:#04x}", chip.chip_id().unwrap());

    // Explicit path: you name the interface (and address) yourself.
    let (bus, _iface) = chip.release();
    let iface = I2cInterface::new(0x32u8); // RV-8803 7-bit address
    let mut chip = Chip::new(bus, iface, ChipConfig::default());
    println!("chip id (explicit): {:#04x}", chip.chip_id().unwrap());
}

#[cfg(target_os = "linux")]
fn main() {
    let bus = linux_embedded_hal::I2cdev::new("/dev/i2c-1").expect("failed to open /dev/i2c-1");
    run(bus);
}

#[cfg(not(target_os = "linux"))]
fn main() {
    use embedded_hal_mock::eh1::i2c::{Mock, Transaction};

    // No real I2C bus here: simulate one. Two reads, one per path in `run`.
    let expectations = [
        Transaction::write_read(0x32, vec![0x0F], vec![0x60]),
        Transaction::write_read(0x32, vec![0x0F], vec![0x60]),
    ];
    let mut bus = Mock::new(&expectations);
    run(bus.clone());
    bus.done();
}
