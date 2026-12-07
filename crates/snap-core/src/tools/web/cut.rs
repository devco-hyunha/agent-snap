//! 바이트 자르기. 상한까지만 자르고 글자 경계를 넘지 않게 맞춤.

/// 바이트를 상한까지만 자른 앞부분. 글자 경계를 넘지 않게 자름.
pub(super) fn cut_bytes(bytes: &[u8], limit: usize) -> &[u8] {
    if bytes.len() <= limit {
        return bytes;
    }
    let mut cut = limit;
    while cut > 0 && !is_char_start(bytes, cut) {
        cut -= 1;
    }
    &bytes[..cut]
}

/// `cut` 위치가 글자 시작인지 확인. 이어지는 계속 바이트(10xxxxxx)는 글자 시작이 아님.
fn is_char_start(bytes: &[u8], cut: usize) -> bool {
    matches!(bytes.get(cut), Some(byte) if byte & 0xC0 != 0x80)
}
