//! 디스크 반영 실패 뒤 원본 보존 시험.
use snap_core::jsonc::SaveError;
use snap_core::jsonc::set_force_sync_fail;
use snap_core::jsonc::write_text_atomic;
use snap_core::locale::save::SAVE_SYNC_TEMP_FAILED;

#[test]
fn sync_failure_keeps_original_before_replace() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let path = base.path().join("snap.jsonc");
    let original = "{ \"language\": \"ko\" }";
    std::fs::write(&path, original).expect("test writes original");

    set_force_sync_fail(true);
    let error = write_text_atomic(&path, "{ \"language\": \"en\" }")
        .expect_err("test expects sync failure before replace");
    set_force_sync_fail(false);

    let message = error.to_string();
    assert!(
        matches!(error, SaveError::SyncTemp { .. }),
        "test expects SyncTemp, got {message}"
    );
    assert!(
        message.contains(SAVE_SYNC_TEMP_FAILED.as_str()),
        "error must name sync failure: {message}"
    );
    let saved = std::fs::read_to_string(&path).expect("test reads original after sync fail");
    assert_eq!(
        saved, original,
        "original must stay when sync fails before replace"
    );
}
