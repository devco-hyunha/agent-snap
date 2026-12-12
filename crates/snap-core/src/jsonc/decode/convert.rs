//! UTF-16 바이트를 UTF-8 문자열로 변환. 짝이 안 맞거나 깨진 짝은 거부.

/// UTF-16 바이트를 UTF-8 문자열로 변환. 짝이 안 맞거나 깨진 짝이면 `None`.
pub fn utf16_bytes_to_utf8(bytes: &[u8], big_endian: bool) -> Option<String> {
    // 남은 바이트가 1개면 짝이 안 맞음. 여기서 거부.
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    let units = bytes.as_chunks::<2>().0.iter().map(|pair| {
        if big_endian {
            u16::from_be_bytes([pair[0], pair[1]])
        } else {
            u16::from_le_bytes([pair[0], pair[1]])
        }
    });
    let decoded: Result<Vec<char>, _> = char::decode_utf16(units).collect();
    Some(decoded.ok()?.into_iter().collect())
}
