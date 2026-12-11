//! 인코딩 감지·변환 창구 5종 시험. 한 표로 확인.
use snap_core::jsonc::decode_bytes;

/// UTF-8 그대로.
#[test]
fn decodes_plain_utf8() {
    let value =
        decode_bytes("{ \"language\": \"ko\" }".as_bytes()).expect("test decodes plain utf8");

    assert!(value.contains("ko"));
}

/// UTF-8 BOM 거름.
#[test]
fn decodes_utf8_with_bom() {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice("{ \"language\": \"ko\" }".as_bytes());

    let value = decode_bytes(&bytes).expect("test decodes utf8 bom");

    assert!(value.contains("ko"));
    assert!(!value.contains('\u{FEFF}'));
}

/// UTF-16 LE 변환.
#[test]
fn decodes_utf16_le() {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in "{ \"language\": \"ko\" }".encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }

    let value = decode_bytes(&bytes).expect("test decodes utf16 le");

    assert!(value.contains("ko"));
}

/// UTF-16 BE 변환.
#[test]
fn decodes_utf16_be() {
    let mut bytes = vec![0xFE, 0xFF];
    for unit in "{ \"language\": \"ko\" }".encode_utf16() {
        bytes.extend_from_slice(&unit.to_be_bytes());
    }

    let value = decode_bytes(&bytes).expect("test decodes utf16 be");

    assert!(value.contains("ko"));
}

/// 깨진 바이트(유효하지 않은 UTF-8)는 오류로 드러남.
#[test]
fn rejects_broken_bytes() {
    let bytes = [0xFF, 0xFD, 0xFE];

    let result = decode_bytes(&bytes);

    assert!(result.is_err(), "broken bytes fail as error");
}
