//! 쓰기 도구 거부 시험. 승인 거부·같은 이름 거부가 쓰기 전에 파일을 지키는지 확인.
//! 도구는 동기 실행이라 승인 판별은 루프의 승인 계약(`run_call`)이 맡으므로 시험도 그 경로를 씀.

use serde_json::json;

use snap_core::agent::run_call;
use snap_core::locale::agent::TOOL_APPROVAL_REJECTED;
use snap_core::locale::symbol::SYMBOL_RENAME_SAME;

use crate::approver::AllowAllAsync;
use crate::approver::RejectAllAsync;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::write_call;
use crate::materials::write_symbol_registry;

/// 이름 바꾸기 승인 거부 시 파일이 그대로 남음.
#[tokio::test]
async fn rejected_rename_does_not_edit() {
    let workspace = Workspace::new();
    let file = workspace.file("sample.py", "def helper():\n    pass\n");
    let before = workspace.read(&file);
    let config = config();
    let context = workspace.context_with_approver(&config, &RejectAllAsync);
    let registry = write_symbol_registry();
    let call = write_call(
        "rename_symbol",
        json!({
            "path": file.display().to_string(),
            "symbol": "helper",
            "new_name": "runner",
        }),
    );

    let text = run_call(&call, &registry, &context).await;

    assert!(
        text.contains(TOOL_APPROVAL_REJECTED.as_str()),
        "rejected rename reports rejection: {text}"
    );
    assert_eq!(
        workspace.read(&file),
        before,
        "rejected rename leaves the file untouched"
    );
}

/// 같은 이름으로 바꾸기는 쓰기 전에 거부됨.
#[tokio::test]
async fn same_name_rename_is_rejected_even_when_approved() {
    let workspace = Workspace::new();
    let file = workspace.file("sample.py", "def helper():\n    pass\n");
    let before = workspace.read(&file);
    let config = config();
    let context = workspace.context_with_approver(&config, &AllowAllAsync);
    let registry = write_symbol_registry();
    let call = write_call(
        "rename_symbol",
        json!({
            "path": file.display().to_string(),
            "symbol": "helper",
            "new_name": "helper",
        }),
    );

    let text = run_call(&call, &registry, &context).await;

    assert!(
        text.contains(SYMBOL_RENAME_SAME.as_str()),
        "same-name rename reports same-name rejection: {text}"
    );
    assert_eq!(
        workspace.read(&file),
        before,
        "same-name rename leaves the file untouched"
    );
}
