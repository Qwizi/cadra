//! [`PublicId`] value type and the encode/decode free functions.

use std::fmt;

use uuid::Uuid;

use crate::base62::{decode_uuid_base62, encode_uuid_base62};
use crate::error::PublicIdError;
use crate::kind::ResourceKind;

/// A decoded Cadra public ID — a prefix plus a UUID.
///
/// Construction generally happens via [`decode`] or [`decode_expected`]. To go back
/// to wire format, use [`encode`] with a [`ResourceKind`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PublicId {
    /// Prefix segment, e.g. `"usr"`.
    pub prefix: String,
    /// Underlying UUID stored in the database.
    pub uuid: Uuid,
}

impl PublicId {
    /// Format `PublicId` back to wire form. Equivalent to `format!("{prefix}_{base62}")`.
    pub fn to_wire(&self) -> String {
        format!("{}_{}", self.prefix, encode_uuid_base62(self.uuid))
    }
}

impl fmt::Display for PublicId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}_{}", self.prefix, encode_uuid_base62(self.uuid))
    }
}

/// Encode a UUID as a wire-format public ID for the given kind.
///
/// `encode(UserKind, uuid) → "usr_abcdef…"`
pub fn encode<K: ResourceKind>(kind: K, uuid: Uuid) -> String {
    format!("{}_{}", kind.prefix(), encode_uuid_base62(uuid))
}

/// Decode any well-formed public ID into a [`PublicId`].
///
/// This **does not validate** that the prefix is one your application uses;
/// see [`decode_expected`] for that.
pub fn decode(value: &str) -> Result<PublicId, PublicIdError> {
    let (prefix, payload) = value.split_once('_').ok_or(PublicIdError::MissingSeparator)?;
    if prefix.is_empty() {
        return Err(PublicIdError::EmptyPrefix);
    }
    if payload.is_empty() {
        return Err(PublicIdError::EmptyPayload);
    }
    let uuid = decode_uuid_base62(payload)?;
    Ok(PublicId { prefix: prefix.to_owned(), uuid })
}

/// Decode a public ID and verify its prefix matches the expected kind. Returns
/// the inner UUID on success.
pub fn decode_expected<K: ResourceKind>(value: &str, expected: K) -> Result<Uuid, PublicIdError> {
    let pid = decode(value)?;
    if pid.prefix != expected.prefix() {
        return Err(PublicIdError::WrongKind { expected: expected.prefix().to_owned(), actual: pid.prefix });
    }
    Ok(pid.uuid)
}

/// Accept either a Cadra-encoded public ID or a raw UUID string. Useful during a
/// migration period when both formats coexist.
///
/// Resolution order:
/// 1. If `value` parses as a raw UUID, return it.
/// 2. Otherwise decode as a public ID and verify the prefix.
pub fn decode_legacy_or_public<K: ResourceKind>(value: &str, expected: K) -> Result<Uuid, PublicIdError> {
    if let Ok(uuid) = Uuid::parse_str(value) {
        return Ok(uuid);
    }
    match decode_expected(value, expected) {
        Ok(uuid) => Ok(uuid),
        // If the value also isn't a valid public ID, surface a clearer "legacy" error.
        Err(PublicIdError::MissingSeparator) | Err(PublicIdError::EmptyPrefix) => {
            Err(PublicIdError::InvalidLegacyUuid(value.to_owned()))
        }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    struct UserKind;
    impl ResourceKind for UserKind {
        fn prefix(&self) -> &'static str {
            "usr"
        }
        fn object(&self) -> &'static str {
            "user"
        }
    }

    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    struct OrgKind;
    impl ResourceKind for OrgKind {
        fn prefix(&self) -> &'static str {
            "org"
        }
        fn object(&self) -> &'static str {
            "organization"
        }
    }

    #[test]
    fn encode_decode_roundtrip() {
        let uuid = Uuid::new_v4();
        let wire = encode(UserKind, uuid);
        assert!(wire.starts_with("usr_"));
        let pid = decode(&wire).unwrap();
        assert_eq!(pid.prefix, "usr");
        assert_eq!(pid.uuid, uuid);
        assert_eq!(decode_expected(&wire, UserKind).unwrap(), uuid);
    }

    #[test]
    fn nil_uuid_encodes_to_fixed_width() {
        let wire = encode(UserKind, Uuid::nil());
        assert_eq!(wire, "usr_0000000000000000000000");
        assert_eq!(decode_expected(&wire, UserKind).unwrap(), Uuid::nil());
    }

    #[test]
    fn wrong_kind_rejected() {
        let wire = encode(UserKind, Uuid::nil());
        let err = decode_expected(&wire, OrgKind).unwrap_err();
        assert!(matches!(err, PublicIdError::WrongKind { .. }));
    }

    #[test]
    fn missing_separator_rejected() {
        assert!(matches!(decode("no-underscore-here"), Err(PublicIdError::MissingSeparator)));
    }

    #[test]
    fn empty_prefix_rejected() {
        assert!(matches!(decode("_0000000000000000000000"), Err(PublicIdError::EmptyPrefix)));
    }

    #[test]
    fn empty_payload_rejected() {
        assert!(matches!(decode("usr_"), Err(PublicIdError::EmptyPayload)));
    }

    #[test]
    fn payload_too_short_rejected() {
        let wire = "usr_abc";
        assert!(matches!(decode(wire), Err(PublicIdError::InvalidPayloadLength { expected: 22, actual: 3 })));
    }

    #[test]
    fn legacy_uuid_fallback_accepts_raw_uuid() {
        let uuid = Uuid::new_v4();
        let raw = uuid.to_string();
        assert_eq!(decode_legacy_or_public(&raw, UserKind).unwrap(), uuid);
    }

    #[test]
    fn legacy_uuid_fallback_still_accepts_public_id() {
        let uuid = Uuid::new_v4();
        let wire = encode(UserKind, uuid);
        assert_eq!(decode_legacy_or_public(&wire, UserKind).unwrap(), uuid);
    }

    #[test]
    fn legacy_uuid_fallback_rejects_garbage_without_separator() {
        assert!(matches!(
            decode_legacy_or_public("garbage", UserKind),
            Err(PublicIdError::InvalidLegacyUuid(_))
        ));
    }

    #[test]
    fn legacy_uuid_fallback_propagates_wrong_kind() {
        let wire = encode(UserKind, Uuid::nil());
        assert!(matches!(decode_legacy_or_public(&wire, OrgKind), Err(PublicIdError::WrongKind { .. })));
    }

    #[test]
    fn display_matches_to_wire() {
        let pid = PublicId { prefix: "usr".into(), uuid: Uuid::nil() };
        assert_eq!(pid.to_string(), "usr_0000000000000000000000");
        assert_eq!(pid.to_string(), pid.to_wire());
    }

    #[test]
    fn prefixes_must_not_contain_underscore() {
        // Documented invariant: a prefix containing '_' breaks `decode` because the
        // split is performed on the FIRST '_'. Confirm the failure mode so anyone
        // attempting to violate the invariant sees a clear test signal.
        let bad_wire = "very_long_prefix_name_0000000000000000000000";
        match decode(bad_wire) {
            Ok(pid) => assert_eq!(pid.prefix, "very", "first-underscore split"),
            Err(PublicIdError::InvalidPayloadLength { .. }) => {
                // Equally acceptable: payload after first '_' is too long.
            }
            other => panic!("unexpected result: {other:?}"),
        }
    }

    #[test]
    fn alphabetic_prefix_is_safe() {
        // Pure alphabetic prefixes round-trip cleanly.
        #[derive(Copy, Clone, Eq, PartialEq, Debug)]
        struct LongKind;
        impl ResourceKind for LongKind {
            fn prefix(&self) -> &'static str {
                "verylongprefix"
            }
            fn object(&self) -> &'static str {
                "verylong"
            }
        }
        let uuid = Uuid::new_v4();
        let wire = encode(LongKind, uuid);
        assert!(wire.starts_with("verylongprefix_"));
        assert_eq!(decode_expected(&wire, LongKind).unwrap(), uuid);
    }
}
