//! 저장 골격 생성 시험. 폴더·파일이 없으면 새로 만듦.
#[test]
fn creates_missing_folder_and_file() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = base.path().join("snap");
    let path = config_dir.join("snap.jsonc");

    snap_core::jsonc::write_text_atomic(&path, "{ \"language\": \"ko\" }")
        .expect("test saves into missing folder");

    let saved = std::fs::read_to_string(&path).expect("test reads saved file");
    assert_eq!(saved, "{ \"language\": \"ko\" }");
}
