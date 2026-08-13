# Passive mode as commands

Passive mode is request and response, which device-driver calls a command. A
command has an address and up to two field sets, one for what we send and one
for what comes back. Dispatch it and device-driver hands all of that to our
transport, then leaves the wire protocol to us.

The datasheet gives us three commands, and they all share the same 7 byte host
to sensor frame:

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
globally. Those `conversion` blocks are doing a lot of work, and they get a
[chapter of their own](./enums.md).

## Requesting a measurement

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
