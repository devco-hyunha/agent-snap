//! 심볼 결과 상한 잘림 시험. 항목 수 상한 초과 시 잘림 표시가 붙는지 확인.

use serde_json::json;

use snap_core::locale::symbol::SYMBOL_OMITTED;
use snap_core::tools::FileSymbols;
use snap_core::tools::Tool;

use crate::materials::Workspace;
use crate::materials::config;

/// 상한(200)을 넘는 정의는 자르고 표시를 붙임.
#[tokio::test]
async fn many_definitions_are_capped_with_omitted_marker() {
    let workspace = Workspace::new();
    let mut source = String::new();
    for index in 0..210 {
        source.push_str(&format!("fn many_fn_{index}() {{}}\n"));
    }
    let file = workspace.file("many.rs", &source);
    let tool = FileSymbols;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": file.display().to_string()}),
        )
        .await;

    let text = outcome.to_string();
    assert!(
        matches!(outcome, snap_core::tools::ToolOutcome::Success { .. }),
        "capped overview still succeeds: {outcome}"
    );
    assert!(
        text.contains(SYMBOL_OMITTED.as_str()),
        "omitted marker present: {text}"
    );
    assert!(text.contains("10"), "omitted count is shown: {text}");
}
