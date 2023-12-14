/// Encodes a slice of bytes into a Base64 string.
///
/// # Examples
///
/// Basic encoding:
///
/// ```
/// let data = b"hello world";
/// let encoded = base64::encode(data);
/// assert_eq!(encoded, "aGVsbG8gd29ybGQ=");
/// ```
///
/// Encoding with padding:
///
/// ```
/// let data = b"hello";
/// let encoded = base64::encode(data);
/// assert_eq!(encoded, "aGVsbG8=");
/// ```
///
/// Encoding an empty slice:
///
/// ```
/// let data = b"";
/// let encoded = base64::encode(data);
/// assert_eq!(encoded, "");
/// ```
const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn encode(input: &[u8]) -> String {
    input
        .chunks(3)
        .flat_map(|chunk| {
            let temp =
                chunk.iter().fold(0u32, |acc, &b| (acc << 8) | b as u32) << (8 * (3 - chunk.len()));

            (0..4)
                .map(move |i| {
                    if i < chunk.len() + 1 {
                        ALPHABET[((temp >> (18 - i * 6)) & 63) as usize] as char
                    } else {
                        '='
                    }
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(encode(b"Sun"), "U3Vu");
    }

    #[test]
    fn test2() {
        assert_eq!(encode(b"Moon"), "TW9vbg==");
    }

    #[test]
    fn test3() {
        assert_eq!(encode(b"Sky"), "U2t5");
    }

    #[test]
    fn test4() {
        assert_eq!(encode(b"A"), "QQ==");
    }
}
