//! High-level, ergonomic driver for the Pms5003.
//!
//! This wraps the generated [`Pms5003Registers`] map with named,
//! purpose-built methods. It is generic over the transport interface, so it can
//! be driven by a real UART or a test mock interchangeably.

use crate::error::{Error, FrameError};
use crate::registers::{Mode, Pms5003Registers, PowerState};

/// Length of an active mode measurement frame.
pub const FRAME_LEN: usize = 32;

pub(crate) const START_BYTES: [u8; 2] = [0x42, 0x4D];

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
    /// Callers reach this only after matching the start bytes, so the header is
    /// taken on trust and only the checksum is verified.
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

/// Driver for the Pms5003.
pub struct Pms5003<I> {
    regs: Pms5003Registers<I>,
}

impl<I> Pms5003<I> {
    /// Build the driver from an already-constructed register interface.
    pub fn new(interface: I) -> Self {
        Self {
            regs: Pms5003Registers::new(interface),
        }
    }

    /// Access the low-level register map directly.
    pub fn registers(&mut self) -> &mut Pms5003Registers<I> {
        &mut self.regs
    }
}

impl<UART> Pms5003<crate::interface::UartInterface<UART>> {
    /// Build the driver on a UART byte stream.
    pub fn new_uart(uart: UART) -> Self {
        Self::new(crate::interface::UartInterface::new(uart))
    }
}

impl<I: device_driver::BufferInterface<AddressType = u8>> Pms5003<I> {
    /// Read one measurement, discarding bytes until a frame header lines up.
    ///
    /// Blocks until a full frame arrives. A sensor that stops transmitting will
    /// hang this call, so wrap it in a timeout if that matters to you.
    pub fn read_measurement(&mut self) -> Result<Measurement, Error<I::Error>> {
        let mut frame = [0u8; FRAME_LEN];

        // A UART carries no framing, so hunt for the start bytes.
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

    /// Wake the sensor back up. Readings need a warm-up period to settle.
    pub fn wake(&mut self) -> Result<(), I::Error> {
        self.regs
            .sleep_set()
            .dispatch(|d| d.set_wake(PowerState::Wake))?;
        Ok(())
    }

    /// Ask for a single measurement. Only valid in passive mode.
    pub fn request_measurement(&mut self) -> Result<Measurement, I::Error> {
        // The generator re-cases field names, so `pm1_0_standard` in the
        // manifest becomes `pm_1_0_standard` here.
        let out = self.regs.read_in_passive_mode().dispatch()?;
        Ok(Measurement {
            pm1_0_standard: out.pm_1_0_standard(),
            pm2_5_standard: out.pm_2_5_standard(),
            pm10_standard: out.pm_10_standard(),
            pm1_0_atmospheric: out.pm_1_0_atmospheric(),
            pm2_5_atmospheric: out.pm_2_5_atmospheric(),
            pm10_atmospheric: out.pm_10_atmospheric(),
            particles_0_3um: out.particles_0_3_um(),
            particles_0_5um: out.particles_0_5_um(),
            particles_1_0um: out.particles_1_0_um(),
            particles_2_5um: out.particles_2_5_um(),
            particles_5_0um: out.particles_5_0_um(),
            particles_10um: out.particles_10_um(),
        })
    }
}

impl<I: device_driver::AsyncBufferInterface<AddressType = u8>> Pms5003<I> {
    /// Read one measurement, discarding bytes until a frame header lines up.
    pub async fn read_measurement_async(&mut self) -> Result<Measurement, Error<I::Error>> {
        let mut frame = [0u8; FRAME_LEN];

        loop {
            self.fill_async(&mut frame[..1]).await?;
            if frame[0] != START_BYTES[0] {
                continue;
            }
            self.fill_async(&mut frame[1..2]).await?;
            if frame[1] == START_BYTES[1] {
                break;
            }
        }

        self.fill_async(&mut frame[2..]).await?;
        Measurement::from_frame(&frame).map_err(Error::Frame)
    }

    async fn fill_async(&mut self, buf: &mut [u8]) -> Result<(), Error<I::Error>> {
        let mut filled = 0;
        while filled < buf.len() {
            let n = self
                .regs
                .active_mode_read()
                .read_async(&mut buf[filled..])
                .await
                .map_err(Error::Transport)?;
            filled += n;
        }
        Ok(())
    }
}
