//! 자격 파일 인코딩별 읽기 시험. UTF-16 LE·BE 파일이 열리고 표 밖 바이트는 거부.

/// UTF-16 LE 자격 파일을 열어 읽음.
#[test]
fn reads_utf16_le_credentials_file() {
    let dir = tempfile::tempdir().expect("test creates temp folder");
    let path = dir.path().join("credentials.jsonc");
    let text = "{ \"api_keys\": { \"primary\": \"primary-value\" } }";
    let mut bytes = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    std::fs::write(&path, bytes).expect("test writes utf16 le credentials file");

    let keys =
        snap_core::config::read_credentials(dir.path()).expect("test reads utf16 le credentials");

    let got =
        snap_core::config::find_api_key(&keys, "primary").expect("test looks up existing name");
    assert_eq!(got.expose(), "primary-value");
}

/// UTF-16 BE 자격 파일을 열어 읽음.
#[test]
fn reads_utf16_be_credentials_file() {
    let dir = tempfile::tempdir().expect("test creates temp folder");
    let path = dir.path().join("credentials.jsonc");
    let text = "{ \"api_keys\": { \"primary\": \"primary-value\" } }";
    let mut bytes = vec![0xFE, 0xFF];
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_be_bytes());
    }
    std::fs::write(&path, bytes).expect("test writes utf16 be credentials file");

    let keys =
        snap_core::config::read_credentials(dir.path()).expect("test reads utf16 be credentials");

    let got =
        snap_core::config::find_api_key(&keys, "primary").expect("test looks up existing name");
    assert_eq!(got.expose(), "primary-value");
}

/// 인코딩을 정할 수 없는 자격 파일은 오류로 드러남(침묵 금지).
#[test]
fn rejects_undetectable_encoding_credentials_file() {
    let dir = tempfile::tempdir().expect("test creates temp folder");
    let path = dir.path().join("credentials.jsonc");
    std::fs::write(&path, [0xB0, 0xA1, 0xC7, 0xC1]).expect("test writes legacy bytes");

    let err =
        snap_core::config::read_credentials(dir.path()).expect_err("test expects encoding failure");

    assert!(
        matches!(
            err,
            snap_core::config::CredentialsError::EncodingFailed { .. }
        ),
        "encoding failure surfaces as error"
    );
}
