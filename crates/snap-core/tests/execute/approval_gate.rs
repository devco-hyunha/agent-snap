//! `execute` 스크립트 안 도구 호출의 승인 게이트 결합 시험.
//! 읽기 전용 즉시 진행·봉인 유지·승인 통과·거부·미주입·기한 만료 경로 각각 확인.
//!
//! 스크립트 경로의 쓰기 분기는 이름이 허용 목록 안(`read_file`)이면서 쓰기 판정만 참인
//! 시험용 도구로 직접 탐. 1차 봉인(허용 목록 4종) 자체는 그대로 두고 확인.

use snap_core::tools::Tool;

use crate::materials;
use crate::materials::{
    AlwaysApprove, AlwaysReject, NoReply, WRITER_RAN_MARK, registry_with_writer_tool,
    run_with_approver, run_with_approver_and_deadline,
};

#[tokio::test]
async fn read_only_tools_skip_the_gate_and_run_at_once() {
    let dir = materials::working_dir_with_file("gate-read.txt", "hello\n");
    let script = r#"call("read_file", {path: "gate-read.txt"})"#;
    let approver = AlwaysReject;

    let got = run_with_approver(
        crate::tools::read_only_registry(),
        dir.as_path(),
        script,
        &approver,
    )
    .await;

    assert_eq!(
        got, "hello\n",
        "read-only tools run at once without asking the approver"
    );
}

#[tokio::test]
async fn unlisted_writer_stays_denied_even_with_approval() {
    let dir = materials::working_dir_with_file("gate-seal.txt", "start\n");
    let script = r#"call("write_file", {path: "gate-seal.txt"})"#;
    let approver = AlwaysApprove;

    let got = run_with_approver(
        crate::tools::read_only_registry(),
        dir.as_path(),
        script,
        &approver,
    )
    .await;

    assert!(
        got.contains(snap_core::locale::execute::EXECUTE_TOOL_DENIED.as_str()),
        "a tool outside the allow list stays denied even with approval: {got}"
    );
}

#[tokio::test]
async fn script_writer_call_runs_after_approval() {
    let dir = materials::working_dir_with_file("gate-writer-ok.txt", "start\n");
    let script = r#"call("read_file", {path: "gate-writer-ok.txt"})"#;

    let got = run_with_approver(
        registry_with_writer_tool(),
        dir.as_path(),
        script,
        &AlwaysApprove,
    )
    .await;

    assert_eq!(
        got, WRITER_RAN_MARK,
        "an approved writer call passes the gate and the tool runs"
    );
}

#[tokio::test]
async fn script_writer_call_does_not_run_when_rejected() {
    let dir = materials::working_dir_with_file("gate-writer-no.txt", "start\n");
    let script = r#"call("read_file", {path: "gate-writer-no.txt"})"#;

    let got = run_with_approver(
        registry_with_writer_tool(),
        dir.as_path(),
        script,
        &AlwaysReject,
    )
    .await;

    assert!(
        got.contains(snap_core::locale::execute::EXECUTE_APPROVAL_REJECTED.as_str())
            && got.contains(snap_core::locale::run::APPROVAL_REJECTED.as_str()),
        "a rejected writer call stops at the gate with the approval reason: {got}"
    );
    assert!(
        !got.contains(WRITER_RAN_MARK),
        "a rejected writer call never runs the tool"
    );
}

#[tokio::test]
async fn script_writer_call_denied_without_approver() {
    let dir = materials::working_dir_with_file("gate-writer-none.txt", "start\n");
    let script = r#"call("read_file", {path: "gate-writer-none.txt"})"#;
    let registry = registry_with_writer_tool();
    let config = materials::config();
    let kit = materials::Kit::new();
    let context = kit.context(dir.as_path(), &config, &materials::ApproveAll);

    let outcome = snap_core::tools::ExecuteScript::new(registry)
        .execute(&context, &serde_json::json!({"script": script}))
        .await;

    let text = outcome.to_string();
    assert!(
        text.contains(snap_core::locale::execute::EXECUTE_APPROVAL_REJECTED.as_str())
            && text.contains(snap_core::locale::run::APPROVAL_MISSING.as_str()),
        "a writer call without an approver is denied with the missing reason: {text}"
    );
    assert!(
        !text.contains(WRITER_RAN_MARK),
        "a writer call without an approver never runs the tool"
    );
}

#[tokio::test]
async fn script_writer_call_denied_after_deadline() {
    let dir = materials::working_dir_with_file("gate-writer-late.txt", "start\n");
    let script = r#"call("read_file", {path: "gate-writer-late.txt"})"#;

    let got = run_with_approver_and_deadline(
        registry_with_writer_tool(),
        dir.as_path(),
        script,
        &NoReply,
        1,
    )
    .await;

    assert!(
        got.contains(snap_core::locale::execute::EXECUTE_APPROVAL_REJECTED.as_str())
            && got.contains(snap_core::locale::run::APPROVAL_EXPIRED.as_str()),
        "a silent approver ends the writer call with the expired reason: {got}"
    );
    assert!(
        !got.contains(WRITER_RAN_MARK),
        "a writer call past the deadline never runs the tool"
    );
}
