use embedded_hal::i2c::I2c;
use rv8803::public::chip::{Chip, ChipConfig, I2cInterface};

fn run<B: I2c>(bus: B)
where
    B::Error: std::fmt::Debug,
{
    // Convenience path: most users stop here.
    let mut chip = Chip::new_i2c(bus, 0x76, ChipConfig::default());
    println!("chip id: {:#04x}", chip.chip_id().unwrap());

    // Explicit path: same result, but you name the interface yourself.
    let bus = chip.release().release();
    let iface = I2cInterface::new(bus, 0x76u8);
    let mut chip = Chip::new(iface, ChipConfig::default());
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
        Transaction::write_read(0x76, vec![0xD0], vec![0x60]),
        Transaction::write_read(0x76, vec![0xD0], vec![0x60]),
    ];
    let mut bus = Mock::new(&expectations);
    run(bus.clone());
    bus.done();
}
