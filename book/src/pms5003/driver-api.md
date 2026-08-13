# The driver methods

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
