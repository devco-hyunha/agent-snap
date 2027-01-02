//! 선택 컨텍스트(메모리 요약·지시 파일 색인) 로더와 `build_request` 연결 시험.

use snap_core::locale::agent::SYSTEM_INSTRUCTION_INDEX_MARK;
use snap_core::locale::agent::SYSTEM_MEMORY_MARK;
use snap_core::run::build_request;
use snap_core::run::load_context_supplement;

#[test]
#[allow(clippy::expect_used)]
fn empty_workspace_skips_supplement_with_none() {
    let temp = tempfile::tempdir().expect("temp dir");
    assert!(load_context_supplement(temp.path()).is_none());
    let request = build_request("과제", temp.path());
    assert!(request.context_supplement.is_none());
}

#[test]
#[allow(clippy::expect_used)]
fn memory_files_are_loaded_and_redacted() {
    let temp = tempfile::tempdir().expect("temp dir");
    let mem_dir = snap_core::agent::memory::memory_dir_for_project(
        &snap_core::config::config_dir(),
        temp.path(),
    );
    std::fs::create_dir_all(&mem_dir).expect("memory dir");
    std::fs::write(
        mem_dir.join("MEMORY.md"),
        "기억 항목 하나 sk-1234567890abcdefghijklmnop",
    )
    .expect("write MEMORY.md");
    std::fs::write(mem_dir.join("standing.md"), "상시 제약: 테스트 필수").expect("write standing");

    let request = build_request("과제", temp.path());
    let _ = std::fs::remove_dir_all(mem_dir.parent().unwrap_or(&mem_dir));
    let supplement = request.context_supplement.expect("supplement exists");
    assert!(supplement.contains(SYSTEM_MEMORY_MARK.as_str()));
    assert!(supplement.contains("기억 항목 하나"));
    assert!(supplement.contains("상시 제약: 테스트 필수"));
    assert!(!supplement.contains("sk-1234567890abcdefghijklmnop"));
}

#[test]
#[allow(clippy::expect_used)]
fn instruction_index_files_are_included_when_present() {
    let temp = tempfile::tempdir().expect("temp dir");
    std::fs::write(temp.path().join("guide.md"), "# 가이드").expect("write guide.md");

    let request = build_request("과제", temp.path());
    let supplement = request.context_supplement.expect("supplement exists");
    assert!(supplement.contains(SYSTEM_INSTRUCTION_INDEX_MARK.as_str()));
    assert!(supplement.contains("guide.md"));
}
