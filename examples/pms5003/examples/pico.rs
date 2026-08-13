//! Run the Pms5003 driver on your laptop against real hardware via a
//! [Pico de Gallo](https://crates.io/crates/pico-de-gallo-hal) USB bridge.
//!
//! ```text
//! cargo run --example pico
//! ```

use pico_de_gallo_hal::Hal;
use pms5003::Pms5003;

fn main() {
    let hal = Hal::new();
    // Baud rate is fixed at the bridge firmware's default.
    let mut dev = Pms5003::new_uart(hal.uart());
    match dev.read_measurement() {
        Ok(m) => println!(
            "PM1.0 {} µg/m³, PM2.5 {} µg/m³, PM10 {} µg/m³",
            m.pm1_0_atmospheric, m.pm2_5_atmospheric, m.pm10_atmospheric
        ),
        Err(e) => eprintln!("error talking to the device: {e:?}"),
    }
}
