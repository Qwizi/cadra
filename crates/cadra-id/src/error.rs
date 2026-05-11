//! Errors raised by public ID parsing and validation.

use thiserror::Error;

/// Every way decoding a Cadra public ID can fail.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum PublicIdError {
    /// String did not contain the `_` separating prefix from payload.
    #[error("missing '_' separator between prefix and payload")]
    MissingSeparator,

    /// Prefix segment was empty (e.g. `"_xxxx..."`).
    #[error("empty prefix")]
    EmptyPrefix,

    /// Payload segment was empty (e.g. `"usr_"`).
    #[error("empty payload")]
    EmptyPayload,

    /// Prefix was non-empty but does not correspond to a registered [`crate::ResourceKind`].
    #[error("unknown prefix: {0}")]
    UnknownPrefix(String),

    /// Payload had the wrong number of bytes.
    #[error("invalid payload length: expected {expected}, got {actual}")]
    InvalidPayloadLength {
        /// Required width (always [`crate::PAYLOAD_LEN`]).
        expected: usize,
        /// Actual number of bytes received.
        actual: usize,
    },

    /// Payload byte at `index` was outside the base62 alphabet.
    #[error("invalid char at index {index}: 0x{byte:02x}")]
    InvalidPayloadCharacter {
        /// Zero-based index of the offending byte within the payload.
        index: usize,
        /// The raw byte value that did not map to a base62 digit.
        byte: u8,
    },

    /// Payload digits represent a value greater than `u128::MAX`.
    #[error("payload exceeds u128 range")]
    PayloadOverflow,

    /// Prefix decoded fine but doesn't match the expected resource kind.
    #[error("wrong resource kind: expected '{expected}', got '{actual}'")]
    WrongKind {
        /// Prefix the caller expected, e.g. `"usr"`.
        expected: String,
        /// Prefix that was actually present in the input.
        actual: String,
    },

    /// Legacy raw-UUID fallback was attempted and the value was not a valid UUID.
    #[error("invalid legacy UUID: {0}")]
    InvalidLegacyUuid(String),
}
