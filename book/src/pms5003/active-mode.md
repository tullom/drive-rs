# Active mode

The device-driver crate we are using provides a human-readable manifest in the
form of a YAML file, where you can add addresses, registers, and register fields
as plain text. The device-driver book is very well written and covers all of
this in much more depth. I will only go through the fields that are most
relevant to the work we are doing with this driver.

Unfortunately, this sensor uses UART, which means there is no addressing and no
register reads. Instead, the sensor streams data out continuously.

## A buffer in the manifest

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

## Decoding a frame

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
