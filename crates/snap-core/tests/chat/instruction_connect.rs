//! 요청 경계 지시 색인 갱신 창구 시험. 파일 변경이 다음 요청 경계에서 반영되고,
//! 읽기 실패 시 마지막 정상본이 보존됨을 확인한다(T4 완료 조건).

use std::fs;
use std::path::Path;

use snap_core::agent::chat::InstructionConnectState;
use snap_core::agent::chat::refresh_instructions;

/// 임시 폴더 아래 파일을 씀.
#[allow(clippy::expect_used)]
fn write_file(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("test creates folders");
    }
    fs::write(&path, text).expect("test writes file");
}

#[test]
fn changed_file_is_reflected_at_the_next_boundary() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let root = temp.path();
    write_file(root, "AGENTS.md", "지시 원문");
    let mut state = InstructionConnectState::default();

    // 첫 경계: 원문이 주입됨.
    let first = refresh_instructions(&mut state, root, true, None);
    assert!(
        first.text.contains("지시 원문"),
        "the first boundary injects the original instruction"
    );

    // 파일이 바뀌면 다음 요청 경계에서 새 문장이 반영됨.
    write_file(root, "AGENTS.md", "고친 지시");
    let second = refresh_instructions(&mut state, root, true, None);
    assert!(
        second.text.contains("고친 지시"),
        "a changed file is reflected at the next boundary"
    );
    assert!(
        second.changed >= 1,
        "the changed file is counted as a change"
    );
}

#[test]
fn unchanged_files_report_no_changes_on_the_next_boundary() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let root = temp.path();
    write_file(root, "AGENTS.md", "지시");
    let mut state = InstructionConnectState::default();
    let _ = refresh_instructions(&mut state, root, true, None);

    // 같은 내용으로 다시 써도(해시 일치) 변경으로 보지 않음.
    write_file(root, "AGENTS.md", "지시");
    let outcome = refresh_instructions(&mut state, root, true, None);
    assert_eq!(outcome.changed, 0, "an identical rewrite is not a change");
}

#[test]
fn a_failed_read_keeps_the_last_good_copy() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let root = temp.path();
    let file = root.join("AGENTS.md");
    fs::write(&file, "정상 지시").expect("test writes instruction file");
    let mut state = InstructionConnectState::default();

    // 첫 경계: 정상 읽기로 정상본이 쌓인다.
    let first = refresh_instructions(&mut state, root, true, None);
    assert!(
        first.text.contains("정상 지시"),
        "the first boundary injects the normal read"
    );
    assert_eq!(first.preserved, 0, "a normal read has nothing preserved");

    // 같은 경계의 파일을 정상 파일로 두고 읽기만 실패하게 만든다:
    // 유효한 UTF-8이 아닌 바이트로 덮어쓰면 수정으로 감지되고 읽기는 실패(Failed)로 잡힌다.
    // (디렉터리로 바꾸면 스캔에서 걸러져 '삭제'로만 보이므로 실패 분기가 아니다.)
    fs::write(&file, [0xff, 0xfe, 0xfd]).expect("test writes invalid utf-8 bytes");

    // 다음 경계: 실패해도 마지막 정상본이 주입되고 보존 수에 걸린다.
    let second = refresh_instructions(&mut state, root, true, None);
    assert_eq!(second.preserved, 1, "the failed read counts as preserved");
    assert!(
        second.text.contains("정상 지시"),
        "the failed read injects the last good copy"
    );
}

#[test]
fn toggle_off_injects_nothing() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let root = temp.path();
    write_file(root, "AGENTS.md", "지시");
    let mut state = InstructionConnectState::default();

    let outcome = refresh_instructions(&mut state, root, false, None);
    assert!(
        outcome.text.is_empty(),
        "a disabled toggle injects no instructions"
    );
}
