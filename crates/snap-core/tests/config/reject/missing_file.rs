//! 설정 거부 파일 없음 시험. 파일 없을 때 읽기 실패.
#[test]
fn rejects_missing_config_file() {
    let dir = tempfile::tempdir().expect("test creates temp folder");

    let err = snap_core::config::read_config(dir.path()).expect_err("test expects missing file");

    assert!(matches!(
        err,
        snap_core::config::ConfigError::ReadFailed { .. }
    ));
}
