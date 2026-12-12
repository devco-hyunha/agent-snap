//! 디스크 반영 뒤 교체 성공 시험.
use snap_core::jsonc::write_text_atomic;

#[test]
fn synced_replace_is_readable_after_persist() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let path = base.path().join("snap.jsonc");
    std::fs::write(&path, "{ \"language\": \"ko\" }").expect("test writes original");

    write_text_atomic(&path, "{ \"language\": \"en\" }")
        .expect("test saves with sync_all before replace");

    let saved = std::fs::read_to_string(&path).expect("test reads synced file");
    assert_eq!(saved, "{ \"language\": \"en\" }");
}
