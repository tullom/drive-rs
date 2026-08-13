# Implementing CommandInterface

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
