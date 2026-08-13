//! Transport interfaces bridging an `embedded-io` UART to the `device-driver`
//! traits.
//!
//! A UART is a byte stream, so the streaming half of the device is exposed
//! through the buffer traits. Passive mode is a request/response protocol on
//! the same wire, so it goes through the command traits instead. Wire framing
//! (start bytes and checksum) lives here; interpreting the payload is
//! `driver.rs`'s job.

use crate::driver::START_BYTES;
use crate::error::{Error, FrameError};

/// Length of a host-to-sensor command frame, and of the echo it gets back.
const CMD_FRAME_LEN: usize = 7;

/// Length of a measurement frame.
const MEASUREMENT_FRAME_LEN: usize = 32;

/// UART transport for the device's byte stream.
///
/// A UART carries no addressing, so this implements the `device-driver` buffer
/// traits rather than the register ones: reads and writes forward straight to
/// `embedded-io` and the buffer address is ignored. For commands the address is
/// the protocol's CMD byte.
pub struct UartInterface<UART> {
    uart: UART,
}

impl<UART> UartInterface<UART> {
    /// Create a new UART transport around a byte stream.
    pub const fn new(uart: UART) -> Self {
        Self { uart }
    }

    /// Release the underlying stream.
    pub fn release(self) -> UART {
        self.uart
    }
}

/// Build a command frame: start bytes, CMD, a 2-byte payload, then a checksum.
///
/// `input` is empty for commands that carry no data, leaving the payload zero.
fn command_frame(address: u8, input: &[u8]) -> [u8; CMD_FRAME_LEN] {
    let mut frame = [0u8; CMD_FRAME_LEN];
    frame[..2].copy_from_slice(&START_BYTES);
    frame[2] = address;
    frame[3..3 + input.len()].copy_from_slice(input);

    let checksum: u16 = frame[..5].iter().map(|&b| u16::from(b)).sum();
    frame[5..].copy_from_slice(&checksum.to_be_bytes());
    frame
}

/// Verify a received frame's trailing checksum against everything before it.
fn verify(frame: &[u8]) -> Result<(), FrameError> {
    let split = frame.len() - 2;
    let expected = u16::from_be_bytes([frame[split], frame[split + 1]]);
    let actual: u16 = frame[..split].iter().map(|&b| u16::from(b)).sum();
    if actual == expected {
        Ok(())
    } else {
        Err(FrameError::Checksum)
    }
}

/// Where the useful bytes sit inside a received frame, given the output length
/// the generated code is expecting.
fn response_shape(output_len: usize) -> (usize, core::ops::Range<usize>) {
    if output_len == 2 {
        (CMD_FRAME_LEN, 3..5)
    } else {
        (MEASUREMENT_FRAME_LEN, 4..28)
    }
}

// Passed through unwrapped so the generated buffer type keeps its `embedded-io`
// impls, which need the error to implement `embedded_io::Error`.
impl<UART: embedded_io::ErrorType> device_driver::BufferInterfaceError for UartInterface<UART> {
    type Error = UART::Error;
}

impl<UART: embedded_io::Read + embedded_io::Write> device_driver::BufferInterface
    for UartInterface<UART>
{
    type AddressType = u8;

    fn write(&mut self, _address: u8, buf: &[u8]) -> Result<usize, Self::Error> {
        self.uart.write(buf)
    }

    fn flush(&mut self, _address: u8) -> Result<(), Self::Error> {
        self.uart.flush()
    }

    fn read(&mut self, _address: u8, buf: &mut [u8]) -> Result<usize, Self::Error> {
        self.uart.read(buf)
    }
}

impl<UART: embedded_io::Read + embedded_io::Write> UartInterface<UART> {
    /// `read` may return a short count, so keep going until the slice is full.
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), Error<UART::Error>> {
        let mut filled = 0;
        while filled < buf.len() {
            filled += self.uart.read(&mut buf[filled..]).map_err(Error::Transport)?;
        }
        Ok(())
    }

    /// Hunt for the start bytes, then read and verify the rest of the frame.
    fn read_frame(&mut self, frame: &mut [u8]) -> Result<(), Error<UART::Error>> {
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
        verify(frame).map_err(Error::Frame)
    }
}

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

impl<UART: embedded_io_async::Read + embedded_io_async::Write> device_driver::AsyncBufferInterface
    for UartInterface<UART>
{
    type AddressType = u8;

    async fn write(&mut self, _address: u8, buf: &[u8]) -> Result<usize, Self::Error> {
        self.uart.write(buf).await
    }

    async fn flush(&mut self, _address: u8) -> Result<(), Self::Error> {
        self.uart.flush().await
    }

    async fn read(&mut self, _address: u8, buf: &mut [u8]) -> Result<usize, Self::Error> {
        self.uart.read(buf).await
    }
}

impl<UART: embedded_io_async::Read + embedded_io_async::Write> UartInterface<UART> {
    async fn fill_async(&mut self, buf: &mut [u8]) -> Result<(), Error<UART::Error>> {
        let mut filled = 0;
        while filled < buf.len() {
            filled += self
                .uart
                .read(&mut buf[filled..])
                .await
                .map_err(Error::Transport)?;
        }
        Ok(())
    }

    async fn read_frame_async(&mut self, frame: &mut [u8]) -> Result<(), Error<UART::Error>> {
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
        verify(frame).map_err(Error::Frame)
    }
}

impl<UART: embedded_io_async::Read + embedded_io_async::Write>
    device_driver::AsyncCommandInterface for UartInterface<UART>
{
    type Error = Error<UART::Error>;
    type AddressType = u8;

    async fn dispatch_command(
        &mut self,
        address: u8,
        _size_bits_in: u32,
        input: &[u8],
        _size_bits_out: u32,
        output: &mut [u8],
    ) -> Result<(), Self::Error> {
        let frame = command_frame(address, input);
        self.uart.write_all(&frame).await.map_err(Error::Transport)?;
        self.uart.flush().await.map_err(Error::Transport)?;

        if output.is_empty() {
            return Ok(());
        }

        let (frame_len, payload) = response_shape(output.len());
        let mut frame = [0u8; MEASUREMENT_FRAME_LEN];
        self.read_frame_async(&mut frame[..frame_len]).await?;
        output.copy_from_slice(&frame[payload]);
        Ok(())
    }
}
