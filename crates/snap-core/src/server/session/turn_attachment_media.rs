//! 턴 요청 첨부 매직바이트 매체 판별. PNG·JPEG·GIF·WebP 4형식만 인식.

use crate::consts::read::MAGIC_GIF;
use crate::consts::read::MAGIC_JPEG;
use crate::consts::read::MAGIC_PNG;
use crate::consts::read::MAGIC_RIFF;
use crate::consts::read::MAGIC_WEBP;
use crate::consts::read::MAGIC_WEBP_HEAD_LEN;

const IMAGE_TYPE_PNG: &str = "image/png";
const IMAGE_TYPE_JPEG: &str = "image/jpeg";
const IMAGE_TYPE_GIF: &str = "image/gif";
const IMAGE_TYPE_WEBP: &str = "image/webp";
const WEBP_RIFF_TAIL: usize = MAGIC_WEBP_HEAD_LEN - MAGIC_RIFF.len();

/// 매직 시그니처로 이미지 매체 이름을 감지함. 4형식만 인식.
#[must_use]
pub fn media_type_of(bytes: &[u8]) -> Option<&'static str> {
    if starts_with(bytes, &MAGIC_PNG) {
        return Some(IMAGE_TYPE_PNG);
    }
    if starts_with(bytes, &MAGIC_JPEG) {
        return Some(IMAGE_TYPE_JPEG);
    }
    if starts_with(bytes, &MAGIC_GIF) {
        return Some(IMAGE_TYPE_GIF);
    }
    if bytes.len() >= MAGIC_WEBP_HEAD_LEN
        && starts_with(bytes, &MAGIC_RIFF)
        && bytes.get(WEBP_RIFF_TAIL..MAGIC_WEBP_HEAD_LEN) == Some(&MAGIC_WEBP)
    {
        return Some(IMAGE_TYPE_WEBP);
    }
    None
}

fn starts_with(bytes: &[u8], prefix: &[u8]) -> bool {
    bytes.len() >= prefix.len() && &bytes[..prefix.len()] == prefix
}
