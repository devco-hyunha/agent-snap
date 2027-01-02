//! `rename_symbol` 승인 통과 시험. 승인 시 이름 치환과 호출부 동시 치환을 확인.

use serde_json::json;

use snap_core::agent::run_call;
use snap_core::locale::symbol::SYMBOL_EDIT_DONE;
use snap_core::tools::CheckpointStore;

use crate::approver::AllowAllAsync;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::write_call;
use crate::materials::write_symbol_registry;

/// 승인하면 이름 바꾸기가 실행됨.
#[allow(clippy::expect_used)]
#[tokio::test]
async fn approved_rename_renames_symbol() {
    let workspace = Workspace::new();
    let file = workspace.file("sample.py", "def helper():\n    pass\n\nhelper()\n");
    let config = config();
    let store = CheckpointStore::new();
    let context = workspace.context_with_checkpoint(&config, &AllowAllAsync, &store);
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
        text.contains(SYMBOL_EDIT_DONE.as_str()),
        "approved rename reports success: {text}"
    );
    let body = workspace.read(&file);
    assert!(body.contains("runner"), "definition renamed: {body}");
    assert!(!body.contains("helper"), "call site renamed too: {body}");
}
