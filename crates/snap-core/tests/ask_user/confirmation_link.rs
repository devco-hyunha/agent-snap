//! 확인(`Rejected`) 연결 경유 시험. 승인 경로 조립이 확인 결과를 `ask_user` 질문 문구로 이어 줌.
//! `ask_question_text`의 프로덕션 호출 경로를 보는 책임 시험.

use serde_json::json;

use snap_core::tools::ApprovalAction;
use snap_core::tools::ask_user_call_arguments;

/// 확인이 필요한 동작은 `ask_user` 호출 인자로 이어지고 문구가 프로덕션 조립을 지남.
#[test]
fn confirmation_action_becomes_ask_user_call() {
    let action = ApprovalAction {
        description: "명령 실행".to_owned(),
        action_key: "command-run".to_owned(),
        tool_name: "run_command".to_owned(),
        command: "git push".to_owned(),
        working_dir: "dir".to_owned(),
    };

    let arguments = ask_user_call_arguments(&action);

    assert_eq!(
        arguments,
        json!({"question": "확인 질문: 명령 실행 (git push)"}),
        "the confirmation path names the action through ask_question_text"
    );
}
