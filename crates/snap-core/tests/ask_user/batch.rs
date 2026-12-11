//! 배치(비대화형) 기록 대기 시험. 질문 기록과 대기, 임의 진행 없음 확인.

use serde_json::json;

use snap_core::locale::ask_user::ASK_USER_BATCH_WAIT;
use snap_core::tools::AskUser;
use snap_core::tools::QuestionState;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::ask_user::QuestionList;

use crate::approver::AllowAll;
use crate::context_shaping::batch_context;
use crate::materials::Workspace;
use crate::materials::config;

/// 배치(비대화형)에서는 질문을 기록하고 대기 표시로 끝남. 진행하지 않음.
#[tokio::test]
async fn batch_records_question_and_waits() {
    let workspace = Workspace::new();
    let config = config();
    let questions = QuestionList::new();
    let context = batch_context(&workspace, &config, &AllowAll, &questions);
    let arguments = json!({"question": "git push를 진행할까요?"});

    let outcome = AskUser.execute(&context, &arguments).await;

    assert_eq!(
        outcome,
        ToolOutcome::Failure {
            reason: ASK_USER_BATCH_WAIT.to_owned(),
        },
        "batch does not proceed on its own"
    );
    let recorded = questions.snapshot();
    assert_eq!(recorded.len(), 1, "question is recorded once");
    assert_eq!(recorded[0].question, "git push를 진행할까요?");
    assert_eq!(recorded[0].state, QuestionState::Awaiting);
}

/// 질문 인자가 없거나 빈 값이면 결손 실패. 기록하지 않음.
#[tokio::test]
async fn missing_question_is_rejected_without_recording() {
    let workspace = Workspace::new();
    let config = config();
    let questions = QuestionList::new();
    let context = batch_context(&workspace, &config, &AllowAll, &questions);

    let missing = AskUser.execute(&context, &json!({})).await;
    let blank = AskUser.execute(&context, &json!({"question": "  "})).await;

    assert!(matches!(missing, ToolOutcome::Failure { .. }));
    assert!(matches!(blank, ToolOutcome::Failure { .. }));
    assert!(
        questions.is_empty(),
        "no question recorded on invalid input"
    );
}
