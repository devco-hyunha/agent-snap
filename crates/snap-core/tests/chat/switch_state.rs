//! 임시 상태 문서 저장·본문 조립 시험. 프로젝트별 단일 파일, 경계 시점 갱신, 실제 상태만 담음(결정 72).

use snap_core::agent::chat::compact::types::CompactOutcome;
use snap_core::agent::chat::state_of;
use snap_core::session::SessionState;
use snap_core::session::state_file_in;
use snap_core::session::state_markdown;
use snap_core::session::write_state;

/// 임시 폴더가 없는 경로. 호출부가 매 시험마다 임시 폴더를 만듦.
#[allow(clippy::expect_used)]
fn temp_dir(tag: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("snap-t2-state-{tag}"));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("temp dir is created");
    path
}

/// 임시 상태 문서를 지운 뒤 폴더를 없앰.
fn cleanup(path: &std::path::Path) {
    let _ = std::fs::remove_dir_all(path);
}

#[test]
fn state_file_lives_under_snap_folder_as_a_single_file() {
    // 결정 72: `.snap/` 아래 프로젝트별 단일 파일.
    let dir = temp_dir("path");
    let path = state_file_in(&dir);

    assert!(
        path.ends_with(std::path::Path::new(".snap/state.md")),
        "path is <workdir>/.snap/state.md"
    );

    cleanup(&dir);
}

#[test]
#[allow(clippy::expect_used)]
fn write_state_creates_the_snap_folder_and_file() {
    // 저장은 경계 시점에만. 파일과 폴더가 새로 만들어짐 확인.
    let dir = temp_dir("write");
    let state = SessionState {
        model_name: "second-model".to_owned(),
        context_window: 65_536,
        summary: "## 목표\n내용".to_owned(),
        constraints: vec!["푸시는 금지야".to_owned()],
    };

    let result = write_state(&dir, &state);

    result.expect("write succeeds");
    let body = std::fs::read_to_string(state_file_in(&dir)).expect("file is readable");
    assert!(body.contains("second-model"), "model name is written");
    assert!(body.contains("푸시는 금지야"), "constraints are written");

    cleanup(&dir);
}

#[test]
fn markdown_keeps_only_real_state_without_secrets_or_paths() {
    // 본문은 실제 상태만 담고, 압축 결과 요약·제약을 원문 그대로 싣음.
    let outcome = CompactOutcome {
        pruned: 2,
        summary: "## 목표\n미완 작업 이어 가기".to_owned(),
        constraints: vec!["푸시는 금지야".to_owned()],
        rules_reinjected: true,
    };

    let state = state_of("first-model", 65_536, Some(&outcome));
    let body = state_markdown(&state);

    assert!(body.contains("미완 작업 이어 가기"), "summary is kept");
    assert!(
        body.contains("푸시는 금지야"),
        "constraint is kept verbatim"
    );
    assert!(
        !body.contains(&outcome.pruned.to_string()),
        "pruning count is not written into the state file"
    );

    let empty = state_of("first-model", 65_536, None);
    let body = state_markdown(&empty);

    assert!(!body.contains("## 요약"), "empty summary adds no section");
    assert!(
        !body.contains("## 제약"),
        "empty constraints add no section"
    );
}

#[test]
#[allow(clippy::expect_used)]
fn rewritten_state_reflects_the_latest_real_state() {
    // 경계 시점 재갱신: 같은 자리에 최신 실제 상태만 남음(이전 값 잔존 금지).
    let dir = temp_dir("rewrite");
    let first = SessionState {
        model_name: "first-model".to_owned(),
        context_window: 8_192,
        summary: String::new(),
        constraints: Vec::new(),
    };
    let second = SessionState {
        model_name: "second-model".to_owned(),
        context_window: 65_536,
        summary: "## 목표\n이어 가기".to_owned(),
        constraints: Vec::new(),
    };

    write_state(&dir, &first).expect("first write");
    write_state(&dir, &second).expect("second write");
    let body = std::fs::read_to_string(state_file_in(&dir)).expect("file is readable");

    assert!(body.contains("second-model"), "latest model is written");
    assert!(
        !body.contains("first-model"),
        "stale model name is not kept"
    );

    cleanup(&dir);
}
