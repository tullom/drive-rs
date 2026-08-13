//! Tests for the Pms5003 driver, driven by an in-memory stream mock so no
//! bus or hardware is required.

use pms5003::{Error, FrameError, Measurement, Mode, Pms5003};
use std::cell::RefCell;
use std::rc::Rc;

/// Build a well-formed active mode frame with a valid trailing checksum.
fn frame() -> [u8; 32] {
    let mut frame = [0u8; 32];
    frame[..4].copy_from_slice(&[0x42, 0x4D, 0x00, 0x1C]);
    for (i, value) in [10u16, 20, 30, 11, 21, 31, 256, 128, 64, 32, 16, 8]
        .into_iter()
        .enumerate()
    {
        let at = 4 + i * 2;
        frame[at..at + 2].copy_from_slice(&value.to_be_bytes());
    }
    let checksum: u16 = frame[..30].iter().map(|&b| u16::from(b)).sum();
    frame[30..].copy_from_slice(&checksum.to_be_bytes());
    frame
}

fn expected() -> Measurement {
    Measurement {
        pm1_0_standard: 10,
        pm2_5_standard: 20,
        pm10_standard: 30,
        pm1_0_atmospheric: 11,
        pm2_5_atmospheric: 21,
        pm10_atmospheric: 31,
        particles_0_3um: 256,
        particles_0_5um: 128,
        particles_1_0um: 64,
        particles_2_5um: 32,
        particles_5_0um: 16,
        particles_10um: 8,
    }
}

/// A fake byte stream that hands out canned bytes and swallows writes.
struct MockStream {
    incoming: Vec<u8>,
    read_pos: usize,
}

impl MockStream {
    fn new(incoming: Vec<u8>) -> Self {
        Self {
            incoming,
            read_pos: 0,
        }
    }

    fn take(&mut self, buf: &mut [u8]) -> usize {
        let n = buf.len().min(self.incoming.len() - self.read_pos);
        buf[..n].copy_from_slice(&self.incoming[self.read_pos..self.read_pos + n]);
        self.read_pos += n;
        n
    }
}

impl device_driver::BufferInterfaceError for MockStream {
    type Error = core::convert::Infallible;
}

impl device_driver::BufferInterface for MockStream {
    type AddressType = u8;

    fn write(&mut self, _address: u8, buf: &[u8]) -> Result<usize, Self::Error> {
        Ok(buf.len())
    }

    fn flush(&mut self, _address: u8) -> Result<(), Self::Error> {
        Ok(())
    }

    fn read(&mut self, _address: u8, buf: &mut [u8]) -> Result<usize, Self::Error> {
        Ok(self.take(buf))
    }
}

impl device_driver::AsyncBufferInterface for MockStream {
    type AddressType = u8;

    async fn write(&mut self, _address: u8, buf: &[u8]) -> Result<usize, Self::Error> {
        Ok(buf.len())
    }

    async fn flush(&mut self, _address: u8) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn read(&mut self, _address: u8, buf: &mut [u8]) -> Result<usize, Self::Error> {
        Ok(self.take(buf))
    }
}

#[test]
fn sync_decodes_a_frame() {
    let mut dev = Pms5003::new(MockStream::new(frame().to_vec()));
    assert_eq!(dev.read_measurement().unwrap(), expected());
}

#[test]
fn resyncs_past_leading_garbage() {
    // A stray 0x42 not followed by 0x4D must not derail the search.
    let mut incoming = vec![0x00, 0x42, 0xFF];
    incoming.extend_from_slice(&frame());

    let mut dev = Pms5003::new(MockStream::new(incoming));
    assert_eq!(dev.read_measurement().unwrap(), expected());
}

#[test]
fn rejects_a_bad_checksum() {
    let mut corrupted = frame();
    corrupted[31] ^= 0xFF;

    let mut dev = Pms5003::new(MockStream::new(corrupted.to_vec()));
    assert_eq!(
        dev.read_measurement(),
        Err(Error::Frame(FrameError::Checksum))
    );
}

#[tokio::test]
async fn async_decodes_a_frame() {
    let mut dev = Pms5003::new(MockStream::new(frame().to_vec()));
    assert_eq!(dev.read_measurement_async().await.unwrap(), expected());
}

// --- Passive mode, exercised through UartInterface so the framing runs too ---

/// A fake UART. Writes are captured through a handle the test keeps hold of,
/// since constructing the driver moves the mock.
struct MockUart {
    incoming: Vec<u8>,
    read_pos: usize,
    written: Rc<RefCell<Vec<u8>>>,
}

impl MockUart {
    fn new(incoming: Vec<u8>) -> (Self, Rc<RefCell<Vec<u8>>>) {
        let written = Rc::new(RefCell::new(Vec::new()));
        let uart = Self {
            incoming,
            read_pos: 0,
            written: Rc::clone(&written),
        };
        (uart, written)
    }
}

impl embedded_io::ErrorType for MockUart {
    type Error = embedded_io::ErrorKind;
}

impl embedded_io::Read for MockUart {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error> {
        let n = buf.len().min(self.incoming.len() - self.read_pos);
        buf[..n].copy_from_slice(&self.incoming[self.read_pos..self.read_pos + n]);
        self.read_pos += n;
        Ok(n)
    }
}

impl embedded_io::Write for MockUart {
    fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
        self.written.borrow_mut().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

/// The 7-byte command frame the sensor echoes back.
fn echo(cmd: u8, data: u16) -> Vec<u8> {
    let mut frame = vec![0x42, 0x4D, cmd];
    frame.extend_from_slice(&data.to_be_bytes());
    let checksum: u16 = frame.iter().map(|&b| u16::from(b)).sum();
    frame.extend_from_slice(&checksum.to_be_bytes());
    frame
}

#[test]
fn set_mode_sends_the_documented_frame() {
    let (uart, written) = MockUart::new(echo(0xE1, 0));
    let mut dev = Pms5003::new_uart(uart);

    dev.set_mode(Mode::Passive).unwrap();

    // 0x42 + 0x4D + 0xE1 = 0x0170.
    assert_eq!(
        *written.borrow(),
        vec![0x42, 0x4D, 0xE1, 0x00, 0x00, 0x01, 0x70]
    );
}

#[test]
fn set_mode_active_puts_the_selector_in_the_low_data_byte() {
    let (uart, written) = MockUart::new(echo(0xE1, 1));
    let mut dev = Pms5003::new_uart(uart);

    dev.set_mode(Mode::Active).unwrap();

    assert_eq!(
        *written.borrow(),
        vec![0x42, 0x4D, 0xE1, 0x00, 0x01, 0x01, 0x71]
    );
}

#[test]
fn sleep_and_wake_use_command_e4() {
    let (uart, written) = MockUart::new(echo(0xE4, 0));
    let mut dev = Pms5003::new_uart(uart);
    dev.sleep().unwrap();
    assert_eq!(written.borrow()[2..5], [0xE4, 0x00, 0x00]);

    let (uart, written) = MockUart::new(echo(0xE4, 1));
    let mut dev = Pms5003::new_uart(uart);
    dev.wake().unwrap();
    assert_eq!(written.borrow()[2..5], [0xE4, 0x00, 0x01]);
}

#[test]
fn request_measurement_decodes_the_generated_field_set() {
    let (uart, written) = MockUart::new(frame().to_vec());
    let mut dev = Pms5003::new_uart(uart);

    let m = dev.request_measurement().unwrap();

    assert_eq!(written.borrow()[2], 0xE2);
    // The manifest bit offsets have to line up with the wire layout, so check
    // every field rather than trusting one.
    assert_eq!(m, expected());
}
