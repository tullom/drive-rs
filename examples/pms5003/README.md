# pms5003

An [`embedded-hal`](https://docs.rs/embedded-hal) driver for the **Pms5003**,
built on the [`device-driver`](https://docs.rs/device-driver) toolkit.

Scaffolded with the [`drive-rs`](https://github.com/OpenDevicePartnership/drive-rs)
driver template.

## Selected configuration

- Interfaces: `gpiouart`
- API mode: `both`

## Layout

- `device.yaml` — the `device-driver` manifest: the single source of truth for the register map.
- `src/registers.rs` — the register map generated from `device.yaml` (committed; do not edit by hand).
- `src/interface.rs` — bridges an `embedded-hal` bus to the register map.
- `src/driver.rs` — the high-level [`Pms5003`] driver with named methods.
- `src/gpio.rs` — discrete GPIO line handling.
- `src/error.rs` — the [`Error`] type.
- `tests/integration.rs` — mock-based tests, no hardware required.
- `examples/pico.rs` — run against real hardware over a Pico de Gallo USB bridge.

## Regenerating the register map

Edit `device.yaml`, then regenerate the committed Rust module:

```sh
cargo install device-driver-cli   # once
device-driver-cli -m device.yaml -o src/registers.rs -d Pms5003Registers
```


## Usage

```rust,ignore
use pms5003::Pms5003;

// Construct on a UART byte stream:
let mut dev = Pms5003::new_uart(uart);
let m = dev.read_measurement()?;
println!("PM2.5: {} µg/m³", m.pm2_5_atmospheric);
```

## Testing

```sh
cargo test
```

## License

Licensed under either of Apache-2.0 or MIT at your option.
