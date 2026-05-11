//! Base62 encoding/decoding of [`Uuid`] values, fixed at 22 ASCII characters.

use uuid::Uuid;

use crate::alphabet::{char_to_value, ALPHABET, PAYLOAD_LEN};
use crate::error::PublicIdError;

/// Encode a UUID as a 22-byte base62 string. Always exactly `PAYLOAD_LEN` characters.
///
/// The nil UUID encodes to twenty-two `'0'` characters.
pub fn encode_uuid_base62(uuid: Uuid) -> String {
    let mut n: u128 = uuid.as_u128();
    let mut buf = [b'0'; PAYLOAD_LEN];
    for i in (0..PAYLOAD_LEN).rev() {
        let r = (n % 62) as usize;
        buf[i] = ALPHABET[r];
        n /= 62;
    }
    debug_assert_eq!(n, 0, "u128 exhausted before all base62 digits emitted");
    // safety: ALPHABET is ASCII only
    String::from_utf8(buf.to_vec()).expect("base62 alphabet is ASCII")
}

/// Decode a 22-byte base62 string into a [`Uuid`]. Rejects wrong length, invalid
/// characters, and values that would overflow `u128`.
pub fn decode_uuid_base62(s: &str) -> Result<Uuid, PublicIdError> {
    let bytes = s.as_bytes();
    if bytes.len() != PAYLOAD_LEN {
        return Err(PublicIdError::InvalidPayloadLength { expected: PAYLOAD_LEN, actual: bytes.len() });
    }
    let mut n: u128 = 0;
    for (i, &b) in bytes.iter().enumerate() {
        let v = char_to_value(b).ok_or(PublicIdError::InvalidPayloadCharacter { index: i, byte: b })?;
        n = n.checked_mul(62).ok_or(PublicIdError::PayloadOverflow)?;
        n = n.checked_add(v as u128).ok_or(PublicIdError::PayloadOverflow)?;
    }
    Ok(Uuid::from_u128(n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nil_roundtrip() {
        let nil = Uuid::nil();
        let s = encode_uuid_base62(nil);
        assert_eq!(s.len(), PAYLOAD_LEN);
        assert_eq!(s, "0".repeat(PAYLOAD_LEN));
        assert_eq!(decode_uuid_base62(&s).unwrap(), nil);
    }

    #[test]
    fn max_roundtrip() {
        let max = Uuid::from_u128(u128::MAX);
        let s = encode_uuid_base62(max);
        assert_eq!(s.len(), PAYLOAD_LEN);
        assert_eq!(decode_uuid_base62(&s).unwrap(), max);
    }

    #[test]
    fn v4_roundtrip_many() {
        for _ in 0..256 {
            let u = Uuid::new_v4();
            let s = encode_uuid_base62(u);
            assert_eq!(s.len(), PAYLOAD_LEN);
            assert_eq!(decode_uuid_base62(&s).unwrap(), u);
        }
    }

    #[test]
    fn v7_roundtrip_many() {
        for _ in 0..256 {
            let u = Uuid::now_v7();
            let s = encode_uuid_base62(u);
            assert_eq!(s.len(), PAYLOAD_LEN);
            assert_eq!(decode_uuid_base62(&s).unwrap(), u);
        }
    }

    #[test]
    fn rejects_wrong_length() {
        assert!(matches!(
            decode_uuid_base62("short"),
            Err(PublicIdError::InvalidPayloadLength { expected: 22, actual: 5 })
        ));
        assert!(matches!(
            decode_uuid_base62(&"x".repeat(23)),
            Err(PublicIdError::InvalidPayloadLength { expected: 22, actual: 23 })
        ));
    }

    #[test]
    fn rejects_invalid_char() {
        // 22-char string but contains '_'
        let bad = "0000000000_00000000000";
        assert!(matches!(
            decode_uuid_base62(bad),
            Err(PublicIdError::InvalidPayloadCharacter { index: 10, byte: b'_' })
        ));
    }

    #[test]
    fn detects_overflow() {
        // largest 22-char base62 = "zzzzzzzzzzzzzzzzzzzzzz" → 62^22 - 1 > u128::MAX
        let way_too_big = "z".repeat(PAYLOAD_LEN);
        assert!(matches!(decode_uuid_base62(&way_too_big), Err(PublicIdError::PayloadOverflow)));
    }

    #[test]
    fn deterministic_encoding() {
        let u = Uuid::from_u128(0x0123_4567_89ab_cdef_0123_4567_89ab_cdef);
        let a = encode_uuid_base62(u);
        let b = encode_uuid_base62(u);
        assert_eq!(a, b);
    }
}
