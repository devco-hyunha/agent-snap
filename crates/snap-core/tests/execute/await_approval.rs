//! `await_approval` 동기 승인 판정 규격 시험.
//! 승인·거부·미주입·무응답 4가지 승인자 답이 게이트 결과를 어떻게 정하는지 확인.

use std::time::Duration;

use snap_core::tools::Approval;
use snap_core::tools::AsyncApprover;
use snap_core::tools::await_approval;

use crate::materials;
use crate::materials::{AlwaysApprove, AlwaysReject, NoReply, RecordingApprover};

/// `write_file` 도구 이름. 등록 목록 조회 키와 같은 문자열.
const WRITE_FILE_TOOL_NAME: &str = "write_file";

#[test]
fn approved_writer_call_passes_the_gate() {
    let approval = await_writer(Some(&AlwaysApprove));

    assert!(
        approval.is_allowed(),
        "an approved writer call passes the gate and may run"
    );
}

#[test]
fn gate_asks_the_approver_before_running() {
    let approver = RecordingApprover::new();
    let _ = await_writer(Some(&approver));

    let records = approver.records();
    assert_eq!(
        records.len(),
        1,
        "the approver is asked exactly once for one writer call"
    );
    assert!(
        !records[0].description.is_empty(),
        "the approval request carries a readable action description"
    );
}

#[test]
fn rejected_writer_call_fails_the_gate() {
    let approval = await_writer(Some(&AlwaysReject));

    assert!(
        !approval.is_allowed(),
        "a rejected writer call does not pass the gate"
    );
    assert_eq!(
        approval,
        Approval::Rejected,
        "the gate reports the approver verdict"
    );
}

#[test]
fn missing_approver_denies_without_waiting() {
    let approval = await_writer(None);

    assert_eq!(
        approval,
        Approval::Missing,
        "a writer call without an approver is denied at once"
    );
}

#[test]
fn silent_approver_denies_after_deadline() {
    // 무응답 승인자는 기한을 넘겨야 끝나므로 짧은 기한을 주입.
    let approval = await_writer_with_deadline(Some(&NoReply), 1);

    assert_eq!(
        approval,
        Approval::Expired,
        "a silent approver ends the wait with the deadline verdict"
    );
}

/// 쓰기 판정 도구의 승인 대기를 설정 기한으로 돌려받은 결과.
fn await_writer(async_approver: Option<&dyn AsyncApprover>) -> Approval {
    let config = materials::config();
    await_writer_with_deadline(async_approver, config.agent.approval_deadline)
}

/// 쓰기 판정 도구의 승인 대기를 정한 기한으로 돌려받은 결과.
#[allow(clippy::expect_used)]
fn await_writer_with_deadline(
    async_approver: Option<&dyn AsyncApprover>,
    seconds: u64,
) -> Approval {
    let deadline = Duration::from_secs(seconds);
    let action = snap_core::tools::command_action(
        WRITE_FILE_TOOL_NAME,
        snap_core::consts::rules::RULE_ACTION_WRITE,
        "시험용 쓰기 동작",
        "dir",
    );

    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("test builds a runtime")
        .block_on(await_approval(
            async_approver,
            action,
            deadline,
            tokio_util::sync::CancellationToken::new(),
        ))
}
