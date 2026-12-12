//! `grep` 패턴·인자 시험. 패턴 인자 결손과 빈 값, 패턴 형식 오류, 일치 없음 안내를 확인함.

use serde_json::json;

use snap_core::tools::GrepText;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn grep_answers_failure_for_missing_pattern() {
    let workspace = Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = GrepText.execute(&context, &json!({})).await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "missing pattern answers failure"
    );
}

#[tokio::test]
async fn grep_answers_failure_for_empty_pattern() {
    let workspace = Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = GrepText.execute(&context, &json!({"pattern": ""})).await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "empty pattern answers failure"
    );
}

#[tokio::test]
async fn grep_answers_failure_for_no_match() {
    let workspace = Workspace::new();
    workspace.write_file("a.txt", "beta\n");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = GrepText
        .execute(&context, &json!({"pattern": "alpha"}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "no match answers failure"
    );
}

#[tokio::test]
async fn grep_answers_failure_for_bad_pattern() {
    let workspace = Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = GrepText.execute(&context, &json!({"pattern": "("})).await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "bad pattern answers failure"
    );
}

#[tokio::test]
async fn grep_answers_failure_for_bad_number_argument() {
    let workspace = Workspace::new();
    workspace.write_file("a.txt", "alpha\n");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = GrepText
        .execute(&context, &json!({"pattern": "alpha", "max_matches": "0"}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "zero max_matches answers failure"
    );
}
