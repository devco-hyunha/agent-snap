//! 인코딩 창구 거부 경로 시험. 레거시 바이트는 변환되지 않고 오류가 드러남.
use snap_core::jsonc::decode_bytes;

/// UTF-16 LE인데 짝이 안 맞으면 오류.
#[test]
fn rejects_odd_length_utf16_le() {
    let bytes = [0xFF, 0xFE, 0x7B, 0x00, 0x22];

    let result = decode_bytes(&bytes);

    assert!(result.is_err(), "odd utf16 le bytes fail as error");
}

/// UTF-16인데 깨진 짝(에스케이프 없는 홀수 서러게이트)이면 오류.
#[test]
fn rejects_broken_utf16_pairs() {
    let bytes = [0xFF, 0xFE, 0x00, 0xD8];

    let result = decode_bytes(&bytes);

    assert!(result.is_err(), "lone surrogate fails as error");
}

/// CP949·EUC-KR처럼 표 밖 첫 바이트는 추측 변환 없이 오류.
#[test]
fn rejects_non_utf_bytes_without_bom() {
    // CP949 한글 바이트(가)는 유효한 UTF-8이 아님.
    let bytes = [0xB0, 0xA1, 0xC7, 0xC1];

    let result = decode_bytes(&bytes);

    assert!(
        result.is_err(),
        "legacy encoding bytes fail instead of guessing"
    );
}

/// 오류 문구에 인코딩 이름이 붙는지 확인. 값은 밝히지 않음.
#[test]
fn error_carries_encoding_name_only() {
    let bytes = [0xFF, 0xFE, 0x00, 0xD8];

    let err = decode_bytes(&bytes).expect_err("test expects broken utf16 le");

    assert!(
        err.to_string().contains("UTF-16 LE"),
        "error carries encoding name"
    );
}
