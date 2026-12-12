//! 설정 파일 인코딩별 읽기 시험. UTF-16 LE·BE 파일의 바이트 읽기 열림 확인.

/// UTF-16 LE 설정 파일을 열어 읽음.
#[test]
fn reads_utf16_le_config_file() {
    let dir = tempfile::tempdir().expect("test creates temp folder");
    let path = dir.path().join("snap.jsonc");
    let text = "{ \"language\": \"ko\" }";
    let mut bytes = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    std::fs::write(&path, bytes).expect("test writes utf16 le config file");

    let config = snap_core::config::read_config(dir.path()).expect("test reads utf16 le config");

    assert_eq!(config.language, "ko");
}

/// UTF-16 BE 설정 파일을 열어 읽음.
#[test]
fn reads_utf16_be_config_file() {
    let dir = tempfile::tempdir().expect("test creates temp folder");
    let path = dir.path().join("snap.jsonc");
    let text = "{ \"language\": \"ko\" }";
    let mut bytes = vec![0xFE, 0xFF];
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_be_bytes());
    }
    std::fs::write(&path, bytes).expect("test writes utf16 be config file");

    let config = snap_core::config::read_config(dir.path()).expect("test reads utf16 be config");

    assert_eq!(config.language, "ko");
}

/// 인코딩을 정할 수 없는 파일은 오류로 드러남(침묵 금지).
#[test]
fn rejects_undetectable_encoding_config_file() {
    let dir = tempfile::tempdir().expect("test creates temp folder");
    let path = dir.path().join("snap.jsonc");
    std::fs::write(&path, [0xB0, 0xA1, 0xC7, 0xC1]).expect("test writes legacy bytes");

    let err =
        snap_core::config::read_config(dir.path()).expect_err("test expects encoding failure");

    assert!(
        matches!(err, snap_core::config::ConfigError::EncodingFailed { .. }),
        "encoding failure surfaces as error"
    );
}
