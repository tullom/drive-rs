#![no_std]
#![doc = concat!("`", env!("CARGO_PKG_NAME"), "` — an embedded-hal driver.")]
//!
//! This crate was scaffolded with the `drive-rs` device-driver template. It is
//! `no_std` and generic over the `embedded-hal` traits, so the same driver runs
//! on real firmware and on a host machine (see `examples/pico.rs`).

pub mod error;
pub use error::{Error, FrameError};

mod driver;
mod interface;
// Generated ahead of time from `device.yaml` by `device-driver-cli`. As
// hand-untouched generated code it is exempt from our lints.
#[allow(clippy::all, clippy::pedantic, clippy::nursery)]
// A register-less manifest generates an empty field-set enum.
#[allow(unused_variables)]
#[rustfmt::skip]
mod registers;

pub use driver::{FRAME_LEN, Measurement, Pms5003};
pub use interface::UartInterface;
// The low-level, generated register map is exposed for advanced use.
pub use registers::{Mode, Pms5003Registers, PowerState};

mod gpio;
pub use gpio::Pms5003Pins;

