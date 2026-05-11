//! `cadra-id` — Stripe-style public IDs for Cadra.
//!
//! A public ID is a wire-format string of the form `"<prefix>_<22-char-base62-payload>"`.
//! The payload is a UUID v4 or v7 (encoded byte-blindly), the prefix is supplied by the
//! resource's [`ResourceKind`] implementation.
//!
//! - Databases store UUIDs.
//! - APIs expose public IDs.
//! - This crate encodes at the response boundary and decodes at the request boundary.
//!
//! ## Quick tour
//!
//! ```
//! use cadra_id::{decode_expected, encode, ResourceKind};
//! use uuid::Uuid;
//!
//! #[derive(Copy, Clone, Eq, PartialEq, Debug)]
//! struct UserKind;
//! impl ResourceKind for UserKind {
//!     fn prefix(&self) -> &'static str { "usr" }
//!     fn object(&self) -> &'static str { "user" }
//! }
//!
//! let uuid = Uuid::nil();
//! let wire = encode(UserKind, uuid);
//! assert_eq!(wire, "usr_0000000000000000000000");
//!
//! let parsed = decode_expected(&wire, UserKind).unwrap();
//! assert_eq!(parsed, uuid);
//! ```

#![deny(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod alphabet;
pub mod base62;
pub mod error;
pub mod kind;
pub mod public_id;
mod serde_impl;

pub use alphabet::{ALPHABET, PAYLOAD_LEN};
pub use base62::{decode_uuid_base62, encode_uuid_base62};
pub use error::PublicIdError;
pub use kind::ResourceKind;
pub use public_id::{decode, decode_expected, decode_legacy_or_public, encode, PublicId};
