//! 자체 base64 인코더·디코더(`data:` URL 접두 처리 포함).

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
const CHUNK_BYTES: usize = 3;
const CHAR_BITS: usize = 8;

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
    if pads > BASE64_PAD_MAX
        || !whole.is_multiple_of(BASE64_UNIT)
        || core.contains(&BASE64_PAD)
        || core_len % BASE64_UNIT == 1
    {
        return None;
    }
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

/// 이미지 바이트를 base64 값으로 인코딩함.
#[must_use]
pub fn encode_base64(bytes: &[u8]) -> String {
    let mut text = String::new();
    for chunk in bytes.chunks(CHUNK_BYTES) {
        let acc = chunk.iter().fold(0u32, |acc, byte| {
            (acc << BASE64_BYTE_BITS) | u32::from(*byte)
        });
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
