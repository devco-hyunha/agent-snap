//! `replace_symbol` 승인 경로 시험. 승인 통과 시 교체 실행, 거부 시 미실행을 확인.
//! 도구는 동기 실행이라 승인 판별은 루프의 승인 계약(`run_call`)이 맡으므로 시험도 그 경로를 씀.

use serde_json::json;

use snap_core::agent::run_call;
use snap_core::locale::agent::TOOL_APPROVAL_REJECTED;
use snap_core::locale::symbol::SYMBOL_EDIT_DONE;
use snap_core::tools::CheckpointStore;

use crate::approver::AllowAllAsync;
use crate::approver::RejectAllAsync;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::write_call;
use crate::materials::write_symbol_registry;

/// 승인하면 교체가 실행됨. 쓰기 도구는 체크포인트 목록이 주입된 컨텍스트를 씀.
#[allow(clippy::expect_used)]
#[tokio::test]
async fn approved_replace_edits_definition() {
    let workspace = Workspace::new();
    let file = workspace.file("sample.py", "def helper():\n    pass\n");
    let config = config();
    let store = CheckpointStore::new();
    let context = workspace.context_with_checkpoint(&config, &AllowAllAsync, &store);
    let registry = write_symbol_registry();
    let call = write_call(
        "replace_symbol",
        json!({
            "path": file.display().to_string(),
            "symbol": "helper",
            "replacement": "def helper():\n    return 1\n",
        }),
    );

    let text = run_call(&call, &registry, &context).await;

    assert!(
        text.contains(SYMBOL_EDIT_DONE.as_str()),
        "approved replace reports success: {text}"
    );
    let body = workspace.read(&file);
    assert!(
        body.contains("return 1"),
        "definition body replaced: {body}"
    );
    assert!(!store.is_empty(), "checkpoint recorded");
}

/// 승인 거부 시 파일이 그대로 남음.
#[tokio::test]
async fn rejected_replace_does_not_edit() {
    let workspace = Workspace::new();
    let file = workspace.file("sample.py", "def helper():\n    pass\n");
    let before = workspace.read(&file);
    let config = config();
    let context = workspace.context_with_approver(&config, &RejectAllAsync);
    let registry = write_symbol_registry();
    let call = write_call(
        "replace_symbol",
        json!({
            "path": file.display().to_string(),
            "symbol": "helper",
            "replacement": "def helper():\n    return 1\n",
        }),
    );

    let text = run_call(&call, &registry, &context).await;

    assert!(
        text.contains(TOOL_APPROVAL_REJECTED.as_str()),
        "rejected replace reports rejection: {text}"
    );
    assert_eq!(
        workspace.read(&file),
        before,
        "rejected replace leaves the file untouched"
    );
}
