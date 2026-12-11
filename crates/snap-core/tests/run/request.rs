//! 단발 실행 루프 입력 조립 시험. 과제 원문 보존과 규범·프로젝트 규칙 채우기만 확인.

use std::path::Path;

use snap_core::agent::read_project_rules;
use snap_core::locale::agent::SYSTEM_NORMS;
use snap_core::run::build_request;

/// 명세 조립: 과제 원문이 변형 없이 담기는지 확인.
#[test]
fn task_keeps_verbatim() {
    let task = "  과제  원문  \n둘째 줄  ";
    let working_dir = Path::new(".");

    let request = build_request(task, working_dir);

    assert_eq!(
        request.task, task,
        "task text stays exactly as given without any trimming"
    );
}

/// 명세 조립: 규범 본문이 시스템 프롬프트에 담기는지 확인.
#[test]
fn norms_fill_system_prompt() {
    let working_dir = Path::new(".");

    let request = build_request("과제", working_dir);

    assert_eq!(
        request.norms, SYSTEM_NORMS,
        "norms body comes from the locale text"
    );
}

/// 명세 조립: 프로젝트 규칙 읽기 결과가 채워지는지 확인.
#[test]
fn project_rules_fill_request() {
    let working_dir = Path::new(".");
    let read = read_project_rules(working_dir);

    let request = build_request("과제", working_dir);

    assert_eq!(
        request.project_rules,
        read.rules_text(),
        "project rules text matches the read result"
    );
    assert_eq!(
        request.project_rules_notice,
        read.notice_text(),
        "project rules notice matches the read result"
    );
}
