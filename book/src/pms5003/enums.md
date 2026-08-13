# Enums instead of raw numbers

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
field set is a `Measurement`". That's why `request_measurement` assembles the
struct by hand once we get to [the driver methods](./driver-api.md). For a
custom type instead of a generated enum, point `conversion` at a path:

```yaml
      conversion: crate::MyType
```

Generated code prepends `super::` to any path that doesn't start with `::` or
`crate`, so write `crate::MyType`.
