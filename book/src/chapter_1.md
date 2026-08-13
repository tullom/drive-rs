# PMS5003 Air Quality Sensor

It's August 2026, and something that's been in the news recently has been the wildfires. It's especially relevant for me, because I live in the Pacific Northwestern United States. In the wake of Washington state's fourth consecutive statewide drought emergency, due to high temperatures and record low snowpack, the eastern half of the state is experiencing numerous wildfires, some of which are over one hundred thousand acres and growing. Aside from the huge ecological damage this is causing, there is also the issue of unhealthy air quality in areas close to the fires. This week, the wind pattern shifted and blew the smoke westward to Seattle.

## Why this sensor?

I am concerned for my health, so I want to build an air quality monitor. Of course, there are many off-the-shelf products that will do this. However, what's the fun in that? Let's take this opportunity to build it ourselves using embedded Rust.

After doing some preliminary research, I found that the main pollutant in wildfire smoke is PM2.5 particles, that is, particles that are 2.5 microns or less in size. The PMS5003 is a low-cost, easy-to-procure air quality sensor that measures exactly that.

## Generating a new driver with `cargo generate`

Our first step is to use drive-rs to generate a template for our driver.

### Prerequisites

drive-rs is a [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/)
template, so we need that tool. We also need `device-driver-cli`, which the
template runs after generation to compile the register manifest into Rust.

```sh
cargo install cargo-generate
cargo install device-driver-cli
```

### Running the template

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

### What we get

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

### Confirming it builds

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

## Reading the datasheet

Next we need to read the datasheet to understand how to get data out of the
sensor.

The datasheet can be found [here](https://cdn-shop.adafruit.com/product-files/3686/plantower-pms5003-manual_v2-3.pdf).

### Electrical connections

Firstly, let's look at the electrical connection. The PMS5003 is powered by 5V,
but its UART logic levels operate at 3.3V. We will be using the Pico de Gallo to
test, [which itself runs at 3.3V](https://balbi.sh/pico-de-gallo/hardware/pinout.html), so we will need an external 5V supply to power
the sensor.

This is also good practice, because the sensor draws a fair amount of current to
run the motor in its fan, as well as the laser diode it uses to measure
particulates. It is never a good idea to pull that much current from a
microcontroller or its onboard regulator, unless it is a high-current regulator.

Next we will hook up the GPIO lines to the `SET` and `RESET` pins on the sensor.
`SET` connects to GPIO 0 on the Pico de Gallo, with that line pulled up to 3.3V
through a 10K resistor. `RESET` connects to GPIO 1 and is pulled up the same
way. `RESET` is active low, so when we want to reset the sensor we drive that
line low.

Finally we connect the UART. The RX line on the sensor goes to the TX line on
the Pico de Gallo, and the TX line on the sensor goes to the RX line on the Pico
de Gallo.

One last tip: don't forget to tie all the grounds together. The Pico de Gallo
ground, the sensor ground, and the power supply ground all need to be connected. 

Now that our electrical connections look good, let's move on to defining the
register set for this sensor.

The device-driver crate we are using provides a human-readable manifest in the
form of a YAML file, where you can add addresses, registers, and register fields
as plain text. The device-driver book is very well written and covers all of
this in much more depth. I will only go through the fields that are most
relevant to the work we are doing with this driver.

Unfortunately, this sensor uses UART, which means there is no addressing and no
register reads. Instead, the sensor streams data out continuously.

> [!NOTE]
> UART makes sense as a good choice here, because it is more robust over longer
> distances than I2C or SPI. We may well want to install this sensor far away
> from our microcontroller, in an industrial setting for example.

### Operating modes

The sensor has two modes, active and passive. Active is the one it starts out
in.

#### Active mode

In active mode the fan is always on, and the sensor continuously takes readings
and reports them on the UART line. The datasheet says that when air quality is
stable, the sensor reports about once every couple of seconds. When air quality
is deteriorating rapidly, it starts sending faster, at roughly one measurement
every half second.

That responsiveness is useful for industrial applications where air quality can
change quickly. The tradeoff is more power draw, a noisier device since the fan
never stops, and a shorter lifespan. Running the fan and the laser diode
continuously, the sensor is only rated for around three years.

#### Passive mode

Passive mode uses a command-response style interface instead. The host initiates
a measurement by writing a frame to the sensor, and the sensor replies with data
in the same format as active mode. Switching to passive mode is just a matter of
sending a command.

## Writing the manifest

### Active mode as a buffer

Active mode is fairly easy to model. It is just a stream of bytes, which
device-driver represents as a buffer. The template already gave us one called
`Stream`, so we can rename it and restrict its access.

```yaml
config:
  buffer_address_type: u8
  default_byte_order: LE
  defmt_feature: defmt

ActiveModeRead:
  type: buffer
  access: RO
  address: 0
  description: >-
    Measurement frames pushed by the sensor while it is in active mode. Framing
    is decoded in `src/driver.rs`, not here.
```

There is not much to configure on a buffer:

- `type` marks the object as a buffer.
- `address` is required and has to fit the `buffer_address_type` from `config`.
    UART has no addresses, so we use 0. The value will matter once we add another
    buffer for passive mode.
- `access` defaults to `RW`, but active mode is read-only. Setting it to `RO`
    also stops us from calling `write` by accident.
- `description` becomes the doc comment on the generated accessor.

There are no fields here. device-driver treats a buffer as raw bytes, so
`default_byte_order` does not apply. The frames themselves are big-endian; we
will handle that when we decode them.

Regenerate the register module:

```sh
device-driver-cli -m device.yaml -o src/registers.rs -d Pms5003Registers
```

The generator converts the object name to snake case, so `ActiveModeRead`
becomes this accessor:

```rust,ignore
impl<I> Pms5003Registers<I> {
    /// Measurement frames pushed by the sensor while it is in active mode.
    pub fn active_mode_read(
        &mut self,
    ) -> device_driver::BufferOperation<'_, I, u8, device_driver::RO> { /* ... */ }
}
```

`BufferOperation` implements the `embedded-io` traits, which gives us `read`.
And because the buffer is marked `RO`, there is no write method.

### Decoding a frame

The datasheet defines a fixed 32-byte, big-endian frame:

| Offset | Bytes | Field |
| --- | --- | --- |
| 0 | 2 | Start bytes, `0x42 0x4D` |
| 2 | 2 | Frame length, always `0x001C` (28) |
| 4 | 2 | PM1.0 concentration, CF=1, µg/m³ |
| 6 | 2 | PM2.5 concentration, CF=1, µg/m³ |
| 8 | 2 | PM10 concentration, CF=1, µg/m³ |
| 10 | 2 | PM1.0 concentration, atmospheric, µg/m³ |
| 12 | 2 | PM2.5 concentration, atmospheric, µg/m³ |
| 14 | 2 | PM10 concentration, atmospheric, µg/m³ |
| 16 | 2 | Particles above 0.3µm per 0.1L |
| 18 | 2 | Particles above 0.5µm per 0.1L |
| 20 | 2 | Particles above 1.0µm per 0.1L |
| 22 | 2 | Particles above 2.5µm per 0.1L |
| 24 | 2 | Particles above 5.0µm per 0.1L |
| 26 | 2 | Particles above 10µm per 0.1L |
| 28 | 2 | Reserved |
| 30 | 2 | Checksum, the sum of bytes 0 to 29 |

We can map that frame onto a plain struct in `src/driver.rs`:

```rust,ignore
/// Length of an active mode measurement frame.
pub const FRAME_LEN: usize = 32;

const START_BYTES: [u8; 2] = [0x42, 0x4D];

/// One decoded measurement frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Measurement {
    /// PM1.0 in µg/m³, CF=1 standard particle.
    pub pm1_0_standard: u16,
    /// PM2.5 in µg/m³, CF=1 standard particle.
    pub pm2_5_standard: u16,
    /// PM10 in µg/m³, CF=1 standard particle.
    pub pm10_standard: u16,
    /// PM1.0 in µg/m³, atmospheric environment.
    pub pm1_0_atmospheric: u16,
    /// PM2.5 in µg/m³, atmospheric environment.
    pub pm2_5_atmospheric: u16,
    /// PM10 in µg/m³, atmospheric environment.
    pub pm10_atmospheric: u16,
    /// Particles above 0.3µm in 0.1L of air.
    pub particles_0_3um: u16,
    /// Particles above 0.5µm in 0.1L of air.
    pub particles_0_5um: u16,
    /// Particles above 1.0µm in 0.1L of air.
    pub particles_1_0um: u16,
    /// Particles above 2.5µm in 0.1L of air.
    pub particles_2_5um: u16,
    /// Particles above 5.0µm in 0.1L of air.
    pub particles_5_0um: u16,
    /// Particles above 10µm in 0.1L of air.
    pub particles_10um: u16,
}

impl Measurement {
    fn from_frame(frame: &[u8; FRAME_LEN]) -> Result<Self, FrameError> {
        let expected = u16::from_be_bytes([frame[30], frame[31]]);
        let actual: u16 = frame[..30].iter().map(|&b| u16::from(b)).sum();
        if actual != expected {
            return Err(FrameError::Checksum);
        }

        let word = |at: usize| u16::from_be_bytes([frame[at], frame[at + 1]]);

        Ok(Self {
            pm1_0_standard: word(4),
            pm2_5_standard: word(6),
            pm10_standard: word(8),
            pm1_0_atmospheric: word(10),
            pm2_5_atmospheric: word(12),
            pm10_atmospheric: word(14),
            particles_0_3um: word(16),
            particles_0_5um: word(18),
            particles_1_0um: word(20),
            particles_2_5um: word(22),
            particles_5_0um: word(24),
            particles_10um: word(26),
        })
    }
}
```

The checksum covers 30 bytes, whose largest possible sum is 7650. A `u16`
accumulator is more than large enough.

Reading the frame is a little fiddly. UART gives us no framing, and we may start
reading halfway through a transmission. Before we trust the next 30 bytes, we
have to scan the stream for the two start bytes:

```rust,ignore
        // The header is the only framing UART gives us: 0x42 immediately
        // followed by 0x4D. Everything before that pair is mid-frame garbage.
        loop {
            // Advance one byte at a time until a candidate first byte shows up.
            self.fill(&mut frame[..1])?;
            if frame[0] != START_BYTES[0] {
                continue;
            }
            // 0x42 also occurs inside payload data, so it is only a header if
            // 0x4D lands directly after it, with no byte in between.
            self.fill(&mut frame[1..2])?;
            if frame[1] == START_BYTES[1] {
                break;
            }
            // Not a header. Both bytes are dropped, so a run like 0x42 0x42
            // 0x4D resyncs on the next frame rather than this one.
        }
```

```rust,ignore
impl<I: device_driver::BufferInterface<AddressType = u8>> Pms5003<I> {
    /// Read one measurement, discarding bytes until a frame header lines up.
    pub fn read_measurement(&mut self) -> Result<Measurement, Error<I::Error>> {
        let mut frame = [0u8; FRAME_LEN];

        loop {
            self.fill(&mut frame[..1])?;
            if frame[0] != START_BYTES[0] {
                continue;
            }
            self.fill(&mut frame[1..2])?;
            if frame[1] == START_BYTES[1] {
                break;
            }
        }

        self.fill(&mut frame[2..])?;
        Measurement::from_frame(&frame).map_err(Error::Frame)
    }

    /// `read` is allowed to return a short count, so keep going until full.
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), Error<I::Error>> {
        let mut filled = 0;
        while filled < buf.len() {
            let n = self
                .regs
                .active_mode_read()
                .read(&mut buf[filled..])
                .map_err(Error::Transport)?;
            filled += n;
        }
        Ok(())
    }
}
```

The loop only exits after finding both start bytes, so `from_frame` can go
straight to checking the checksum.

A bad checksum is a frame error, so add a variant for it in `src/error.rs`:

```rust,ignore
pub enum Error<E> {
    /// An error from the underlying transport (UART or GPIO pin).
    Transport(E),
    /// A frame arrived but did not decode.
    Frame(FrameError),
}

/// Why a measurement frame could not be decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FrameError {
    /// The trailing checksum did not match the bytes before it.
    Checksum,
}
```

> [!WARNING]
> `fill` will spin forever if the sensor stops talking. At this layer, a
> zero-byte read is indistinguishable from a slow one. Before shipping this
> driver, we should add a timeout or race an async read against a timer.

### Passive mode as commands

Passive mode is request and response, which device-driver calls a command. A
command has an address and up to two field sets, one for what we send and one
for what comes back. Dispatch it and device-driver hands all of that to our
transport, then leaves the wire protocol to us.

The datasheet gives us three commands, and they all share the same 7 byte host to sensor
frame:

| Offset | Bytes | Field |
| --- | --- | --- |
| 0 | 2 | Start bytes, `0x42 0x4D` |
| 2 | 1 | Command |
| 3 | 2 | Data |
| 5 | 2 | Checksum, the sum of bytes 0 to 4 |

| Command | Value | Data | Response |
| --- | --- | --- | --- |
| Change mode | `0xE1` | 0 passive, 1 active | Echoes the command frame |
| Read in passive mode | `0xE2` | unused | A 32 byte measurement frame |
| Sleep or wake | `0xE4` | 0 sleep, 1 wake | Echoes the command frame |

The command byte is the obvious address, so `command_address_type` joins
`buffer_address_type` in the config. And while we're in there, flip
`default_byte_order` to `BE`. Every multi-byte value on this device is
big-endian, and the field sets have no way of knowing that unless we say so:

```yaml
config:
  buffer_address_type: u8
  command_address_type: u8
  default_byte_order: BE
  defmt_feature: defmt
```

Now the two simpler commands. Each one sends a 16 bit data word and gets the same
word echoed back, so `fields_in` and `fields_out` end up looking alike:

```yaml
ChangeMode:
  type: command
  address: 0xE1
  description: >-
    Switch the sensor between passive and active reporting. The sensor echoes
    the command back.
  size_bits_in: 16
  fields_in:
    mode:
      base: uint
      start: 0
      end: 16
      description: Which reporting mode the sensor should use.
      conversion:
        name: Mode
        description: Reporting mode of the sensor.
        Passive: 0
        Active: 1
        Unknown: catch_all
  size_bits_out: 16
  fields_out:
    mode:
      base: uint
      start: 0
      end: 16
      description: The mode the sensor echoed back.
      conversion: Mode

SleepSet:
  type: command
  address: 0xE4
  description: >-
    Put the sensor to sleep or wake it up. The sensor echoes the command back.
  size_bits_in: 16
  fields_in:
    wake:
      base: uint
      start: 0
      end: 16
      description: Whether the sensor should be running or asleep.
      conversion:
        name: PowerState
        description: Whether the fan and laser diode are running.
        Sleep: 0
        Wake: 1
        Unknown: catch_all
  size_bits_out: 16
  fields_out:
    wake:
      base: uint
      start: 0
      end: 16
      description: The state the sensor echoed back.
      conversion: PowerState
```

You only need `size_bits_in` and `size_bits_out` when the matching field set is
there. Anything wider than a byte also needs a byte order, and we just set that
globally.

### Enums instead of raw numbers

Those `conversion` blocks are worth slowing down on. They do most of the work
that makes this driver pleasant to call.

Without them, `mode` and `wake` are plain `u16`s, and the API looks like this:

```rust,ignore
dev.change_mode().dispatch(|d| d.set_mode(0))?;
dev.sleep_set().dispatch(|d| d.set_wake(1))?;
```

Is 0 passive or active? Is 1 asleep or awake? The answer is in the datasheet,
which means every user has to go and dig it out. And nothing stops somebody
passing 7. It compiles fine, but it is invalid to the sensor.

With the conversion in place, the same calls read for themselves:

```rust,ignore
dev.change_mode().dispatch(|d| d.set_mode(Mode::Passive))?;
dev.sleep_set().dispatch(|d| d.set_wake(PowerState::Sleep))?;
```

The magic numbers are out of the call site and live in one place now, the
manifest, which is where anything copied off a datasheet belongs anyways.

The toolkit writes the enum and both conversions for us:

```rust,ignore
/// Reporting mode of the sensor.
#[repr(u16)]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mode {
    Passive = 0,
    Active = 1,
    Unknown(u16) = 2,
}

impl From<u16> for Mode { /* ... */ }
impl From<Mode> for u16 { /* ... */ }
```

The `description` on the conversion turned into the doc comment, and
`defmt::Format` is derived behind the feature we named in `config`. Log a `Mode`
over defmt and you get `Passive` instead of `0`.

A few details that took me a moment to work out:

**Reuse the enum by name.** The conversion is spelled out once, on `fields_in`.
`fields_out` just says `conversion: Mode`, and the toolkit points it at the enum
it already wrote. Spell it out twice and you get a name collision.

**`catch_all` keeps the getter infallible.** The field is 16 bits, so there are
65536 possible values and we have named two of them. Drop the `catch_all` and
the toolkit still runs, still exits zero, and quietly writes this into
`src/registers.rs`:

```rust,ignore
core::compile_error! {
    "Not all bitpatterns are covered on non-try conversion enum `Mode` in object `ChangeMode` on field `mode`"
}
```

So the check is real, it just lands at `cargo build` instead of at generation
time.

`catch_all` soaks up the values we didn't name and keeps the raw number, so a
sensor echoing something strange shows up as `Mode::Unknown(9)` rather than a
panic or a quiet lie. If you'd rather it didn't, `default` folds the unknown
values onto a variant you pick and throws the number away, and `try_conversion`
makes the getter hand back a `Result`.

**Conversions work one field at a time.** This is the constraint that shapes
everything downstream. A field converts to any type implementing `From<INTEGER>`
for reads and `Into<INTEGER>` for writes, but there is no way to say "this whole
field set is a `Measurement`". That's why `request_measurement` further down
assembles the struct by hand. For a custom type instead of a generated enum,
point `conversion` at a path:

```yaml
      conversion: crate::MyType
```

Generated code prepends `super::` to any path that doesn't start with `::` or
`crate`, so write `crate::MyType`.

`ReadInPassiveMode` is the fun one. It sends no data, so there is no `fields_in`
at all. The response is the same measurement frame from active mode, except this
time we let device-driver decode it instead of doing it by hand. The transport
strips the header and the checksum before handing anything over, so the field
set only has to cover the 24 payload bytes:

```yaml
ReadInPassiveMode:
  type: command
  address: 0xE2
  description: >-
    Request a single measurement while in passive mode. The framing bytes and
    checksum are stripped by the interface, so this field set covers only the
    24 payload bytes.
  size_bits_out: 192
  fields_out:
    pm1_0_standard:
      base: uint
      start: 176
      end: 192
      description: PM1.0 in ug/m3, CF=1 standard particle.
    pm2_5_standard:
      base: uint
      start: 160
      end: 176
      description: PM2.5 in ug/m3, CF=1 standard particle.
    # ...and so on down to particles_10um at 0..16
```

Those offsets run backwards, which might look strange. A field
set is one long bit string, and under `BE` the first byte on the wire sits at
the *top* of it. In a 192 bit set that puts byte 0 at bits 184 to 192. So the
value at payload byte offset `n` lives at bits `(22 - n) * 8` through
`(24 - n) * 8`. The first field starts at 176, and every field after it drops by
16.

> [!TIP]
> Don't take my word on the arithmetic. Push a known frame through a mock and
> assert on every single field. That test is in
> `tests/integration.rs` as `request_measurement_decodes_the_generated_field_set`.

Regenerate, and we get one accessor per command:

```sh
device-driver-cli -m device.yaml -o src/registers.rs -d Pms5003Registers
```

```rust,ignore
pub fn change_mode(&mut self) -> CommandOperation<'_, I, u8, ChangeModeFieldsIn, ChangeModeFieldsOut>
pub fn read_in_passive_mode(&mut self) -> CommandOperation<'_, I, u8, (), ReadInPassiveModeFieldsOut>
pub fn sleep_set(&mut self) -> CommandOperation<'_, I, u8, SleepSetFieldsIn, SleepSetFieldsOut>
```

Note the `()` on `ReadInPassiveMode`. No input field set means `dispatch` takes
no closure.

### Implementing CommandInterface

The trait itself is one method:

```rust,ignore
pub trait CommandInterface {
    type Error;
    type AddressType: Copy;

    fn dispatch_command(
        &mut self,
        address: Self::AddressType,
        size_bits_in: u32,
        input: &[u8],
        size_bits_out: u32,
        output: &mut [u8],
    ) -> Result<(), Self::Error>;
}
```

device-driver hands us the command byte and the packed input, then expects the
response payload back in `output`. We define the transport and thus everything in between belongs to us. That is the start bytes and the checksum on the way out, and finding the frame again in
the stream on the way back.

We pick the error type here too, which is where the framing errors end up
living:

```rust,ignore
impl<UART: embedded_io::Read + embedded_io::Write> device_driver::CommandInterface
    for UartInterface<UART>
{
    type Error = Error<UART::Error>;
    type AddressType = u8;

    fn dispatch_command(
        &mut self,
        address: u8,
        _size_bits_in: u32,
        input: &[u8],
        _size_bits_out: u32,
        output: &mut [u8],
    ) -> Result<(), Self::Error> {
        let frame = command_frame(address, input);
        self.uart.write_all(&frame).map_err(Error::Transport)?;
        self.uart.flush().map_err(Error::Transport)?;

        if output.is_empty() {
            return Ok(());
        }

        let (frame_len, payload) = response_shape(output.len());
        let mut frame = [0u8; MEASUREMENT_FRAME_LEN];
        self.read_frame(&mut frame[..frame_len])?;
        output.copy_from_slice(&frame[payload]);
        Ok(())
    }
}
```

Building the outgoing frame is easy. A command that carries no data leaves
`input` empty and the payload at zero, which happens to be exactly what `0xE2`
wants:

```rust,ignore
fn command_frame(address: u8, input: &[u8]) -> [u8; CMD_FRAME_LEN] {
    let mut frame = [0u8; CMD_FRAME_LEN];
    frame[..2].copy_from_slice(&START_BYTES);
    frame[2] = address;
    frame[3..3 + input.len()].copy_from_slice(input);

    let checksum: u16 = frame[..5].iter().map(|&b| u16::from(b)).sum();
    frame[5..].copy_from_slice(&checksum.to_be_bytes());
    frame
}
```

Reading the response takes one small trick. Two different shapes come back
depending on the command, and `output.len()` already tells us which, since it
falls straight out of `size_bits_out` in the manifest. Two bytes is an echoed
command frame. Anything longer is a passive measurement:

```rust,ignore
fn response_shape(output_len: usize) -> (usize, core::ops::Range<usize>) {
    if output_len == 2 {
        (CMD_FRAME_LEN, 3..5)
    } else {
        (MEASUREMENT_FRAME_LEN, 4..28)
    }
}
```

`read_frame` is the same header hunt we wrote for active mode, generalised over
the frame length, with a checksum verify before it returns. Both frame shapes
park the checksum in the last two bytes, so one implementation covers them.

### The driver methods

With the plumbing done, the user API is very simple. `Mode` and `PowerState` come
out of the generated module, so there is nothing to hand-write here:

```rust,ignore
use crate::registers::{Mode, PowerState};

impl<I: device_driver::CommandInterface<AddressType = u8>> Pms5003<I> {
    /// Switch the sensor between passive and active reporting.
    pub fn set_mode(&mut self, mode: Mode) -> Result<(), I::Error> {
        self.regs.change_mode().dispatch(|d| d.set_mode(mode))?;
        Ok(())
    }

    /// Stop the fan and the laser diode.
    pub fn sleep(&mut self) -> Result<(), I::Error> {
        self.regs
            .sleep_set()
            .dispatch(|d| d.set_wake(PowerState::Sleep))?;
        Ok(())
    }

    /// Ask for a single measurement. Only valid in passive mode.
    pub fn request_measurement(&mut self) -> Result<Measurement, I::Error> {
        let out = self.regs.read_in_passive_mode().dispatch()?;
        Ok(Measurement {
            pm1_0_standard: out.pm_1_0_standard(),
            pm2_5_standard: out.pm_2_5_standard(),
            // ...
        })
    }
}
```

One small gotcha to watch for. Device-driver re-cases field names, so
`pm1_0_standard` in the manifest comes out as `pm_1_0_standard` in Rust, and
`particles_0_3um` turns into `particles_0_3_um`.

The command methods return `I::Error` directly, and our interface sets that to
`Error<UART::Error>`, so callers see one error type whether they came in through
active mode or passive.

Using it looks like this:

```rust,ignore
let mut dev = Pms5003::new_uart(uart);
dev.set_mode(Mode::Passive)?;
let m = dev.request_measurement()?;
```


