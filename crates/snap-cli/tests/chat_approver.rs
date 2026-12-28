//! 대화형 터미널 승인자 단위 시험. 입력 해석·비대화형 거부·세션 허용 목록 확인.

#[path = "../src/chat_approver/mod.rs"]
#[allow(dead_code)]
mod chat_approver;

use chat_approver::ApprovalChoice;
use chat_approver::TerminalApprover;
use chat_approver::parse_approval_choice;
use snap_core::tools::Approval;
use snap_core::tools::ApprovalAction;
use snap_core::tools::AsyncApprover;

fn sample_action() -> ApprovalAction {
    ApprovalAction {
        description: "명령 실행".to_owned(),
        action_key: "command-run".to_owned(),
        tool_name: "run_command".to_owned(),
        command: "echo hi".to_owned(),
        working_dir: ".".to_owned(),
    }
}

#[test]
fn parses_approval_choices_safely() {
    assert_eq!(parse_approval_choice("1"), ApprovalChoice::Once);
    assert_eq!(parse_approval_choice("y"), ApprovalChoice::Once);
    assert_eq!(parse_approval_choice("YES"), ApprovalChoice::Once);
    assert_eq!(parse_approval_choice("2"), ApprovalChoice::Session);
    assert_eq!(parse_approval_choice("session"), ApprovalChoice::Session);
    assert_eq!(parse_approval_choice(""), ApprovalChoice::Reject);
    assert_eq!(parse_approval_choice("n"), ApprovalChoice::Reject);
    assert_eq!(parse_approval_choice("maybe"), ApprovalChoice::Reject);
}

#[tokio::test]
async fn non_interactive_approver_rejects_without_blocking() {
    let approver = TerminalApprover::with_interactive(false);
    let decision = approver.request(sample_action()).await;
    assert_eq!(decision, Approval::Rejected);
}
