//! 턴 요청 첨부 검증·이미지 블록 조립 창구.
//! 첨부는 base64 디코딩 → 매직 시그니처 → 크기 상한 순으로 검사하고, 통과분만 이미지 블록으로 조립함.

use serde_json::Map;
use serde_json::Value;

use crate::consts::read::IMAGE_MAX_BYTES;
use crate::consts::read::MAGIC_GIF;
use crate::consts::read::MAGIC_JPEG;
use crate::consts::read::MAGIC_PNG;
use crate::consts::read::MAGIC_RIFF;
use crate::consts::read::MAGIC_WEBP;
use crate::consts::read::MAGIC_WEBP_HEAD_LEN;
use crate::locale::server::ATTACHMENT_MARK;
use crate::server::session::turn_attachment_types::AttachmentBody;
use crate::server::session::turn_attachment_types::AttachmentIssue;
use crate::server::session::turn_attachment_types::AttachmentOutcome;
use crate::server::session::turn_attachment_types::DecodedAttachment;

const BASE64_UNIT: usize = 4;
const BASE64_BITS: u32 = 6;
const BASE64_BYTE_BITS: u32 = 8;
const BASE64_BITS_MASK: u32 = 0x3F;
const BASE64_BYTE_MASK: u32 = 0xFF;
const BASE64_PAD: u8 = b'=';
const BASE64_PAD_MAX: usize = 2;
const BASE64_TRIM: [u8; 4] = [b' ', b'\t', 0x0D, 0x0A];
const BASE64_ALPHABET: [u8; 64] = *b"ABCDEFGHIJKLMNOPQRSTUVWXYZ\
abcdefghijklmnopqrstuvwxyz0123456789+/";
const DATA_URL_PREFIX: &str = "data:";
const DATA_URL_VALUE_MARK: char = ',';
const IMAGE_TYPE_PNG: &str = "image/png";
const IMAGE_TYPE_JPEG: &str = "image/jpeg";
const IMAGE_TYPE_GIF: &str = "image/gif";
const IMAGE_TYPE_WEBP: &str = "image/webp";
const BLOCK_TYPE_KEY: &str = "type";
const BLOCK_TYPE_IMAGE: &str = "image_url";
const BLOCK_IMAGE_KEY: &str = "image_url";
const BLOCK_URL_KEY: &str = "url";
const ISSUE_JOIN: &str = "; ";
const CHUNK_BYTES: usize = 3;
const CHAR_BITS: usize = 8;
const WEBP_RIFF_TAIL: usize = MAGIC_WEBP_HEAD_LEN - MAGIC_RIFF.len();

impl DecodedAttachment {
    /// 판별 매체와 이미지 바이트로 첨부를 만들음.
    #[must_use]
    pub const fn new(media_type: &'static str, bytes: Vec<u8>) -> Self {
        Self { media_type, bytes }
    }

    /// OpenAI 호환 요청이 받는 `data:` 첨부 문자열.
    #[must_use]
    pub fn data_url(&self) -> String {
        let encoded = encode_base64(&self.bytes);
        format!("data:{};base64,{}", self.media_type, encoded)
    }
}

impl AttachmentOutcome {
    /// 미첨부 사유를 합친 안내 문구. 사유가 없으면 없음.
    #[must_use]
    pub fn notice(&self) -> Option<String> {
        let joined = self
            .issues
            .iter()
            .map(AttachmentIssue::to_string)
            .collect::<Vec<String>>()
            .join(ISSUE_JOIN);
        (!joined.is_empty()).then(|| format!("{ATTACHMENT_MARK} {joined}"))
    }
}

/// 첨부 원문 목록을 통과 첨부와 미첨부 문제로 나눈다. 입력 순서를 지킴.
#[must_use]
pub fn split_attachments(items: &[AttachmentBody]) -> AttachmentOutcome {
    let mut accepted = Vec::new();
    let mut issues = Vec::new();
    for item in items {
        let Some(bytes) = decode_base64(&item.data) else {
            issues.push(AttachmentIssue::Undecodable);
            continue;
        };
        let Some(media_type) = media_type_of(&bytes) else {
            issues.push(AttachmentIssue::Unsupported);
            continue;
        };
        if bytes.len() > IMAGE_MAX_BYTES {
            issues.push(AttachmentIssue::OverLimit);
            continue;
        }
        accepted.push(DecodedAttachment::new(media_type, bytes));
    }
    AttachmentOutcome { accepted, issues }
}

/// 통과 첨부를 `content` 배열에 얹는 이미지 블록으로 조립함. 첨부가 없으면 없음.
#[must_use]
pub fn image_blocks(accepted: &[DecodedAttachment]) -> Option<Vec<Value>> {
    if accepted.is_empty() {
        return None;
    }
    let blocks = accepted
        .iter()
        .map(|attachment| {
            let mut image = Map::new();
            image.insert(
                BLOCK_URL_KEY.to_owned(),
                Value::String(attachment.data_url()),
            );
            let mut block = Map::new();
            block.insert(
                BLOCK_TYPE_KEY.to_owned(),
                Value::String(BLOCK_TYPE_IMAGE.to_owned()),
            );
            block.insert(BLOCK_IMAGE_KEY.to_owned(), Value::Object(image));
            Value::Object(block)
        })
        .collect();
    Some(blocks)
}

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
    if is_webp(bytes) {
        return Some(IMAGE_TYPE_WEBP);
    }
    None
}

/// base64 문자열을 디코딩함. `data:` 첨부는 값 부분만 보고, 실패는 없음.
#[must_use]
pub fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let payload = data_url_payload(text.trim());
    let chars: Vec<u8> = payload
        .as_bytes()
        .iter()
        .copied()
        .filter(|byte| !BASE64_TRIM.contains(byte))
        .collect();
    let pads = chars.iter().filter(|byte| **byte == BASE64_PAD).count();
    let whole = chars.len();
    let core_len = whole - pads;
    let core = &chars[..core_len];
    // 검사는 패드 개수·전체 길이·본문 안 패드·조각 마지막 모양 순서로 본다.
    // 정상 값은 전체 길이가 4의 배수이고, 패드를 뺀 본문 길이를 4로 나눈 나머지는 0·2·3만 나옴(패드가 1일 때 3, 2일 때 2). 나머지 1은 무효.
    if pads > BASE64_PAD_MAX
        || !whole.is_multiple_of(BASE64_UNIT)
        || core.contains(&BASE64_PAD)
        || core_len % BASE64_UNIT == 1
    {
        return None;
    }
    //조각 개수는 패드를 포함한 전체 길이로 세고, 산출 바이트는 조각당 3바이트에서 패드 수를 뺀 값.
    let groups = whole / BASE64_UNIT;
    let produced = groups * CHUNK_BYTES - pads;
    let mut out = vec![0u8; produced];
    let mut acc: u32 = 0;
    let mut bits: u32 = 0;
    let mut filled: usize = 0;
    for byte in core {
        let value = BASE64_ALPHABET.iter().position(|symbol| symbol == byte)?;
        acc = (acc << BASE64_BITS) | u32::try_from(value).ok()?;
        bits += BASE64_BITS;
        if bits >= BASE64_BYTE_BITS {
            bits -= BASE64_BYTE_BITS;
            out[filled] = u8::try_from((acc >> bits) & BASE64_BYTE_MASK).ok()?;
            filled += 1;
            acc &= (1u32 << bits) - 1;
        }
    }
    Some(out)
}

/// 이미지 바이트를 base64 값으로 인코딩함. 새 의존성 없이 쓰는 자체 인코더.
/// 조각은 최대 3바이트(24비)이므로 값 자리 계산을 `u32`로 함.
#[must_use]
pub fn encode_base64(bytes: &[u8]) -> String {
    let mut text = String::new();
    for chunk in bytes.chunks(CHUNK_BYTES) {
        let acc = chunk.iter().fold(0u32, |acc, byte| {
            (acc << BASE64_BYTE_BITS) | u32::from(*byte)
        });
        //조각이 3바이트에 못 미치면 빈 자리는 0으로 채움.
        let fill_bits = u32::try_from((CHUNK_BYTES - chunk.len()) * CHAR_BITS).unwrap_or(0);
        let value = acc << fill_bits;
        let letters = chunk.len() + 1;
        for index in 0..letters {
            let shift_span = u32::try_from(BASE64_UNIT - 1 - index).unwrap_or(0);
            let shift = BASE64_BITS * shift_span;
            let picked = u8::try_from((value >> shift) & BASE64_BITS_MASK).unwrap_or(0);
            text.push(char::from(BASE64_ALPHABET[usize::from(picked)]));
        }
        for _ in letters..BASE64_UNIT {
            text.push(char::from(BASE64_PAD));
        }
    }
    text
}

/// `data:`로 시작하는 첨부는 값 부분만 디코딩 대상으로 봄.
fn data_url_payload(text: &str) -> &str {
    let Some(rest) = text.strip_prefix(DATA_URL_PREFIX) else {
        return text;
    };
    match rest.find(DATA_URL_VALUE_MARK) {
        Some(at) => &rest[at + DATA_URL_VALUE_MARK.len_utf8()..],
        None => "",
    }
}

/// webp는 `RIFF`와 12번째 자리 `WEBP`를 함께 봐야 형식이 정해짐.
fn is_webp(bytes: &[u8]) -> bool {
    bytes.len() >= MAGIC_WEBP_HEAD_LEN
        && starts_with(bytes, &MAGIC_RIFF)
        && bytes.get(WEBP_RIFF_TAIL..MAGIC_WEBP_HEAD_LEN) == Some(&MAGIC_WEBP)
}

/// 접두가 붙어 있는 자리부터 같은 바이트로 시작하는지.
fn starts_with(bytes: &[u8], prefix: &[u8]) -> bool {
    bytes.len() >= prefix.len() && &bytes[..prefix.len()] == prefix
}
