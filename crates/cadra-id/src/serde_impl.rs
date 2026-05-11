//! Serde Serialize/Deserialize impls for [`PublicId`].
//!
//! [`PublicId`] is represented as its wire string form (`"usr_…"`) in JSON / similar.

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::public_id::{decode, PublicId};

impl Serialize for PublicId {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        ser.serialize_str(&self.to_wire())
    }
}

impl<'de> Deserialize<'de> for PublicId {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = PublicId;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a Cadra public ID string, e.g. \"usr_abcdef…\"")
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<PublicId, E> {
                decode(v).map_err(E::custom)
            }
            fn visit_string<E: de::Error>(self, v: String) -> Result<PublicId, E> {
                decode(&v).map_err(E::custom)
            }
        }
        de.deserialize_str(V)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::public_id::encode;
    use crate::ResourceKind;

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

    #[test]
    fn serializes_as_wire_string() {
        let uuid = uuid::Uuid::nil();
        let pid = PublicId { prefix: "usr".into(), uuid };
        let json = serde_json::to_string(&pid).unwrap();
        assert_eq!(json, r#""usr_0000000000000000000000""#);
    }

    #[test]
    fn deserializes_from_wire_string() {
        let json = r#""usr_0000000000000000000000""#;
        let pid: PublicId = serde_json::from_str(json).unwrap();
        assert_eq!(pid.prefix, "usr");
        assert_eq!(pid.uuid, uuid::Uuid::nil());
    }

    #[test]
    fn rejects_invalid_format_with_useful_error() {
        let json = r#""bad-format""#;
        let res: Result<PublicId, _> = serde_json::from_str(json);
        assert!(res.is_err());
    }

    #[test]
    fn roundtrip_via_serde() {
        let uuid = uuid::Uuid::new_v4();
        let wire = encode(UserKind, uuid);
        let json = serde_json::to_string(&wire).unwrap();
        let parsed: PublicId = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.prefix, "usr");
        assert_eq!(parsed.uuid, uuid);
    }
}
