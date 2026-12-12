//! 대화형 대기 시험. 비동기 승인자가 있으면 질문을 결과로 남기고 배치 기록 목록은 건드리지 않음.

use serde_json::json;

use snap_core::tools::AskUser;
use snap_core::tools::Tool;
use snap_core::tools::ask_user::QuestionList;
use snap_core::tools::success;

use crate::approver::AllowAll;
use crate::context_shaping::batch_context;
use crate::context_shaping::interactive_context;
use crate::fake_approver::AlwaysApproveAsync;
use crate::materials::Workspace;
use crate::materials::config;

/// 대화형에서는 질문을 결과로 남기고 대기. 기록 목록은 비어 있음.
#[tokio::test]
async fn interactive_returns_question_without_recording() {
    let workspace = Workspace::new();
    let config = config();
    let async_approver = AlwaysApproveAsync;
    let questions = QuestionList::new();
    let context = interactive_context(&workspace, &config, &AllowAll, &async_approver, &questions);
    let arguments = json!({"question": "계속할까요?"});

    let outcome = AskUser.execute(&context, &arguments).await;

    assert_eq!(
        outcome,
        success("계속할까요?".to_owned()),
        "interactive keeps the question for the approval path"
    );
    assert!(
        questions.is_empty(),
        "interactive path does not touch the batch record list"
    );
}

/// 대화형과 배치 결과 차이(판정은 비동기 승인자 유무 하나).
#[tokio::test]
async fn interactive_and_batch_outcomes_differ() {
    let workspace = Workspace::new();
    let config = config();
    let async_approver = AlwaysApproveAsync;
    let interactive_questions = QuestionList::new();
    let batch_questions = QuestionList::new();
    let arguments = json!({"question": "진행할까요?"});

    let interactive = AskUser
        .execute(
            &interactive_context(
                &workspace,
                &config,
                &AllowAll,
                &async_approver,
                &interactive_questions,
            ),
            &arguments,
        )
        .await;
    let batch = AskUser
        .execute(
            &batch_context(&workspace, &config, &AllowAll, &batch_questions),
            &arguments,
        )
        .await;

    assert_ne!(
        interactive, batch,
        "the two paths return different outcomes"
    );
    assert!(
        interactive_questions.is_empty(),
        "interactive records nothing"
    );
    assert_eq!(batch_questions.len(), 1, "batch records the question");
}
