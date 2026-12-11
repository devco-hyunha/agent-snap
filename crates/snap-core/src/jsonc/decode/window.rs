//! 바이트 입력을 알맞은 인코딩으로 열어 UTF-8 문자열로 내는 창구.

use crate::jsonc::decode::bom::Encoding;
use crate::jsonc::decode::bom::detect_encoding;
use crate::jsonc::decode::convert::utf16_bytes_to_utf8;
use crate::jsonc::decode::error::UnsupportedEncoding;

/// 바이트를 인코딩별로 열어 UTF-8 문자열로 만듦.
/// 판정 표 정본은 `detect_encoding`, 변환은 `utf16_bytes_to_utf8`.
pub fn decode_bytes(bytes: &[u8]) -> Result<String, UnsupportedEncoding> {
    let encoding = detect_encoding(bytes);
    let body = encoding.body_bytes(bytes);
    let utf8 = match encoding {
        Encoding::Utf8 | Encoding::Utf8Bom => String::from_utf8(body.to_vec()).ok(),
        Encoding::Utf16Le => utf16_bytes_to_utf8(body, false),
        Encoding::Utf16Be => utf16_bytes_to_utf8(body, true),
    };
    utf8.ok_or(UnsupportedEncoding { encoding })
}
