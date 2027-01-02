//! AGENTS.md 표시가 요청 기록에 남는 책임만 확인.
//! 화면 창구 표시는 `read` 시험이 담당하고, 이 파일은 요청 기록 한 곳만 봄.

use snap_core::agent::LoopRequest;
use snap_core::agent::MessageRecord;
use snap_core::agent::ProjectRulesRead;
use snap_core::agent::Role;
use snap_core::agent::read_project_rules;
use snap_core::agent::start_record;
use snap_core::agent::system_text;
use snap_core::locale::agent::PROJECT_RULES_MISSING;
use snap_core::locale::agent::SYSTEM_PROJECT_RULES_MARK;

use crate::r#loop::materials::MODEL_ID;
use crate::r#loop::materials::NORMS;
use crate::r#loop::materials::TASK;

use crate::materials::test_dir;
use crate::project::materials::working_folder;

/// AGENTS.md 읽기 결과를 채운 루프 입력.
fn request_with(read: &ProjectRulesRead) -> LoopRequest {
    let mut request = LoopRequest::new(MODEL_ID, TASK, NORMS, test_dir().as_path());
    request.fill_project_rules(read);
    request
}

/// AGENTS.md 읽기 결과로 요청 기록을 쌓음. `start_record`가 요청 입력에서 읽는 그대로.
fn record_of(request: &LoopRequest) -> MessageRecord {
    start_record(request)
}

/// 기록의 시스템 메시지 본문.
fn system_message(record: &MessageRecord) -> String {
    record
        .messages()
        .iter()
        .find(|message| message.role == Role::System)
        .map(|message| message.content.clone())
        .unwrap_or_default()
}

#[test]
fn record_carries_missing_notice_in_system_message() {
    let request = request_with(&ProjectRulesRead::Missing);

    let system = system_message(&record_of(&request));

    assert!(
        system.contains(PROJECT_RULES_MISSING.as_str()),
        "request record carries the missing notice: {system}"
    );
    assert!(
        system.starts_with(NORMS),
        "norms stay at the head of the system message: {system}"
    );
}

#[test]
fn record_carries_rules_text_after_norms() {
    let rules = "프로젝트 지시 원문";
    let read = ProjectRulesRead::Present {
        text: rules.to_owned(),
    };
    let request = request_with(&read);

    let system = system_message(&record_of(&request));

    assert!(
        system.contains(SYSTEM_PROJECT_RULES_MARK.as_str()) && system.contains(rules),
        "request record carries the rules text after the norms: {system}"
    );
    assert!(
        !system.contains(PROJECT_RULES_MISSING.as_str()),
        "present file carries no missing notice: {system}"
    );
}

#[test]
fn record_without_notice_keeps_system_message_plain() {
    let read = ProjectRulesRead::Present {
        text: "지시 한 줄".to_owned(),
    };
    let request = request_with(&read);

    let system = system_message(&record_of(&request));

    assert_eq!(
        system,
        system_text(NORMS, Some("지시 한 줄")),
        "plain present file adds no notice line to the record"
    );
}

#[test]
fn read_of_missing_folder_fills_notice_for_record() {
    let (_temp, dir) = working_folder();
    let read = read_project_rules(dir.as_path());

    let request = request_with(&read);

    assert_eq!(
        request.project_rules_notice.as_deref(),
        Some(PROJECT_RULES_MISSING.as_str()),
        "missing folder fills the notice the record carries"
    );
    assert!(
        request.project_rules.is_none(),
        "missing folder fills no rules text"
    );
}
