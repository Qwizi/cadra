//! Base62 alphabet used by Cadra public IDs.

/// Stripe-style base62 alphabet: digits, uppercase letters, lowercase letters.
pub const ALPHABET: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// Fixed payload width for a UUID encoded as base62. 128 bits ≈ 21.5 base62 digits;
/// rounded up to 22 to make the encoding bijective on the UUID space.
pub const PAYLOAD_LEN: usize = 22;

/// Map an ASCII byte to its base62 value, or `None` if outside the alphabet.
#[inline]
pub(crate) fn char_to_value(byte: u8) -> Option<u32> {
    match byte {
        b'0'..=b'9' => Some((byte - b'0') as u32),
        b'A'..=b'Z' => Some(10 + (byte - b'A') as u32),
        b'a'..=b'z' => Some(36 + (byte - b'a') as u32),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alphabet_is_unique_and_sorted_by_value() {
        for (i, &b) in ALPHABET.iter().enumerate() {
            assert_eq!(char_to_value(b), Some(i as u32), "byte {b} index {i}");
        }
    }

    #[test]
    fn invalid_chars_rejected() {
        for b in [b' ', b'-', b'_', b'.', b'/', b'+', 0u8, 0xff] {
            assert!(char_to_value(b).is_none(), "byte {b} should be invalid");
        }
    }
}
