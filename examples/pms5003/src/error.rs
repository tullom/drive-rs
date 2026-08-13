//! Error types for the Pms5003 driver.

/// Errors returned by the Pms5003 driver.
///
/// The generic parameter `E` is the error type of the underlying transport:
/// the `embedded-io` UART error, or a GPIO pin error. It is preserved (never
/// stringified or discarded) so callers can distinguish, for example, a framing
/// error from a transient glitch and choose to retry or re-init.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error<E> {
    /// An error from the underlying transport (UART or GPIO pin).
    Transport(E),
    /// A frame arrived but did not decode.
    Frame(FrameError),
}

/// Why a measurement frame could not be decoded.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FrameError {
    /// The trailing checksum did not match the bytes before it.
    Checksum,
}

impl<E: core::fmt::Debug> core::fmt::Display for Error<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Transport(e) => write!(f, "transport error: {e:?}"),
            Error::Frame(e) => write!(f, "frame error: {e:?}"),
        }
    }
}

impl<E: core::fmt::Debug> core::error::Error for Error<E> {}
