//! 파일 심볼 개요·선언 위치 시험. `file_symbols`·`find_declaration`을 확인.

use serde_json::json;

use snap_core::tools::FileSymbols;
use snap_core::tools::FindDeclaration;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::config;

const RUST_SOURCE: &str = "fn helper() -> i32 {\n    1\n}\n\nstruct Box2 {\n    value: i32,\n}\n\nfn main() {\n    helper();\n}\n";

/// `file_symbols`는 파일 전체 정의 목록을 돌려줌.
#[tokio::test]
async fn file_symbols_lists_all_definitions() {
    let workspace = Workspace::new();
    let file = workspace.file("sample.rs", RUST_SOURCE);
    let tool = FileSymbols;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": file.display().to_string()}),
        )
        .await;

    let text = outcome.to_string();
    assert!(
        matches!(outcome, ToolOutcome::Success { .. }),
        "overview succeeds: {outcome}"
    );
    assert!(text.contains("helper"), "lists helper: {text}");
    assert!(text.contains("Box2"), "lists struct: {text}");
    assert!(text.contains("main"), "lists main: {text}");
}

/// `find_declaration`은 선언 위치를 정의 목록과 같은 형태로 돌려줌.
#[tokio::test]
async fn declaration_reports_definition_position() {
    let workspace = Workspace::new();
    let file = workspace.file("sample.rs", RUST_SOURCE);
    let tool = FindDeclaration;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": file.display().to_string(), "symbol": "Box2"}),
        )
        .await;

    let text = outcome.to_string();
    assert!(
        matches!(outcome, ToolOutcome::Success { .. }),
        "declaration succeeds: {outcome}"
    );
    assert!(text.contains("Box2"), "result names the symbol: {text}");
    assert!(text.contains("struct"), "result carries kind label: {text}");
}
