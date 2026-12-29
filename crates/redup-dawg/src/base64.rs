//! Base64 decoding for values stored in `BytesDAWG` and `RecordDAWG`.

/// Decodes base64 into a byte sequence.
///
/// Mirrors the practical semantics of `binascii.a2b_base64` for dictionary
/// payloads: stray characters and trailing `=` padding are ignored, and
/// incomplete trailing bits are dropped.
pub(crate) fn decode(input: &[u8]) -> Vec<u8> {
    fn val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }

    let mut out = Vec::with_capacity(input.len() / 4 * 3);
    let mut acc: u32 = 0;
    let mut bits: u32 = 0;
    for &b in input {
        if b == b'=' {
            break;
        }
        let Some(v) = val(b) else {
            continue;
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xFF) as u8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::decode;

    #[test]
    fn decodes_padded_and_unpadded_payloads() {
        assert_eq!(decode(b""), b"");
        assert_eq!(decode(b"aGk="), b"hi");
        assert_eq!(decode(b"aGk"), b"hi");
        assert_eq!(decode(b"AAIABQ=="), [0, 2, 0, 5]);
    }

    #[test]
    fn ignores_stray_characters() {
        assert_eq!(decode(b"aG\nk="), b"hi");
        assert_eq!(decode(b"!!"), b"");
    }
}
