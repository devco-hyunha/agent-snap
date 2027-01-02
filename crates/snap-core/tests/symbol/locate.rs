//! 심볼 위치 탐색 시험. `find_symbol` 정의 찾기·종류 인자·미검출을 확인.

use serde_json::json;

use snap_core::locale::symbol::SYMBOL_COUNT;
use snap_core::locale::symbol::SYMBOL_FALLBACK_TEXT;
use snap_core::locale::symbol::SYMBOL_NOT_FOUND;
use snap_core::tools::FindSymbol;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::config;

const RUST_SOURCE: &str = "fn helper() -> i32 {\n    1\n}\n\nstruct Box2 {\n    value: i32,\n}\n\nfn main() {\n    helper();\n}\n";

/// 이름으로 함수 정의를 찾음.
#[tokio::test]
async fn finds_function_definition_in_rust_file() {
    let workspace = Workspace::new();
    let file = workspace.file("sample.rs", RUST_SOURCE);
    let tool = FindSymbol;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": file.display().to_string(), "symbol": "helper"}),
        )
        .await;

    let text = outcome.to_string();
    assert!(
        matches!(outcome, ToolOutcome::Success { .. }),
        "found definition succeeds: {outcome}"
    );
    assert!(
        text.contains(SYMBOL_COUNT.as_str()),
        "result carries count: {text}"
    );
    assert!(text.contains("helper"), "result names the symbol: {text}");
    assert!(text.contains("1-3"), "result carries line range: {text}");
}

/// 종류 인자가 다르면 트리로 못 찾고 텍스트 검색 폴백으로 흐름.
#[tokio::test]
async fn kind_mismatch_falls_back_to_text_search() {
    let workspace = Workspace::new();
    let file = workspace.file("sample.rs", RUST_SOURCE);
    let tool = FindSymbol;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({
                "path": file.display().to_string(),
                "symbol": "helper",
                "kind": "class",
            }),
        )
        .await;

    let text = outcome.to_string();
    assert!(
        text.contains(SYMBOL_FALLBACK_TEXT.as_str()) || text.contains("helper"),
        "kind mismatch shows fallback text results: {text}"
    );
}

/// 없는 이름은 미검출 안내.
#[tokio::test]
async fn missing_symbol_reports_not_found() {
    let workspace = Workspace::new();
    let file = workspace.file("sample.rs", RUST_SOURCE);
    let tool = FindSymbol;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": file.display().to_string(), "symbol": "no-such-name"}),
        )
        .await;

    assert!(
        outcome.to_string().contains(SYMBOL_NOT_FOUND.as_str()),
        "unknown symbol fails as not found: {outcome}"
    );
}
