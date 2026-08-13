# Generating a new driver with `cargo generate`

Our first step is to use drive-rs to generate a template for our driver.

## Prerequisites

drive-rs is a [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/)
template, so we need that tool. We also need `device-driver-cli`, which the
template runs after generation to compile the register manifest into Rust.

```sh
cargo install cargo-generate
cargo install device-driver-cli
```

## Running the template

```sh
cargo generate --git https://github.com/OpenDevicePartnership/drive-rs template --allow-commands
```

The trailing `template` picks out the template subfolder inside the repository.
The `--allow-commands` flag gives the post-generation hook permission to shell
out to `device-driver-cli`. If you leave it off, `cargo-generate` asks you to
confirm interactively instead.

The template asks three questions:

1. **Project name.** Kebab-case. It becomes the crate name, and its PascalCase
   form becomes the driver struct name.
2. **interfaces.** A multi-select of `gpio`, `i2c`, `spi`, and `uart`. Pick at
   least one, since picking none aborts generation.
3. **mode.** `sync`, `async`, or `both`. This gets resolved at generation time,
   so the crate you end up with has no feature flags to reason about later.

The PMS5003 talks over a 3.3V serial link at 9600 baud, so `uart` is the
interface we want. It also has two discrete control lines, `SET` and `RESET`.
Driving `SET` low puts the sensor to sleep, and `RESET` is active low. So we
want `gpio` as well.

```text
🤷   Project Name: pms5003
🤷   Which bus/interface(s) does the device use? [uart, gpio]
🤷   Generate blocking, async, or both APIs? both
```

## What we get

```text
pms5003/
├── Cargo.toml            # embedded-io + embedded-hal + device-driver runtime
├── README.md
├── device.yaml           # device-driver manifest, the source of truth
├── src/
│   ├── lib.rs            # #![no_std] crate root
│   ├── error.rs          # generic Error<E> that preserves the underlying error
│   ├── registers.rs      # generated from device.yaml (don't edit by hand)
│   ├── interface.rs      # UartInterface: bridges embedded-io to device-driver
│   ├── driver.rs         # the high-level Pms5003 type and its constructors
│   └── gpio.rs           # Pms5003Pins: the discrete SET and RESET lines
├── tests/
│   └── integration.rs    # mock-based tests, no hardware required
└── examples/
    └── pico.rs           # runs against real hardware over a Pico de Gallo bridge
```

We didn't pick `i2c` or `spi`, so neither of those transports got emitted at
all. The template prunes what it doesn't need instead of gating it behind
features.

A UART is a byte stream rather than an addressable register file, and
`UartInterface` reflects that. It implements device-driver's `BufferInterface`
on top of [`embedded-io`](https://docs.rs/embedded-io). An I2C or SPI driver
would get `RegisterInterface` instead. So the driver hands us `read_stream` and
`write_stream` rather than register accessors, which suits the PMS5003. All it
does is push a fixed-size measurement frame out of its TX line about once a
second.

The GPIO lines are handled separately from the transport. Since we picked a bus
too, the template names the type `Pms5003Pins` and gives it one output and one
input, which is the usual reset-out, interrupt-in arrangement. But the PMS5003
drives two outputs, so that pair is one of the first things we'll need to
change.

## Confirming it builds

The generated crate compiles and passes its tests before we've written any
PMS5003-specific code.

```sh
cd pms5003
cargo test
cargo clippy -- -D warnings
```

It's `no_std`, so it builds for a bare-metal target too:

```sh
rustup target add thumbv7em-none-eabihf
cargo build --target thumbv7em-none-eabihf
```

That's a known-good starting point. Next we need to replace the template's
placeholder register map with the real one from the PMS5003 datasheet.
