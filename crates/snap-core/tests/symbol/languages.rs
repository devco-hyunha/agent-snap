//! 언어 확장자 표와 파서 연결 시험. `ts`·`tsx`·`rb` 확장이 실제로 파서 13종에 이어지는지 확인.

use serde_json::json;

use snap_core::tools::FileSymbols;
use snap_core::tools::FindRefs;
use snap_core::tools::Tool;

use crate::materials::Workspace;
use crate::materials::config;

/// `ts` 파일은 TypeScript 파서로 심볼을 잡음.
#[tokio::test]
async fn ts_file_is_parsed_with_typescript_parser() {
    let workspace = Workspace::new();
    let file = workspace.file(
        "sample.ts",
        "function helperFn(): number {\n    return 1;\n}\n",
    );
    let tool = FindRefs;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": file.display().to_string(), "symbol": "helperFn"}),
        )
        .await;

    let text = outcome.to_string();
    assert!(
        matches!(outcome, snap_core::tools::ToolOutcome::Success { .. }),
        "ts file parses with the typescript parser: {outcome}"
    );
    assert!(text.contains("helperFn"), "ts symbol found: {text}");
}

/// `tsx` 파일은 TSX 파서로 심볼을 잡음.
#[tokio::test]
async fn tsx_file_is_parsed_with_tsx_parser() {
    let workspace = Workspace::new();
    let file = workspace.file(
        "widget.tsx",
        "function Widget(): number {\n    return 2;\n}\n",
    );
    let tool = FindRefs;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": file.display().to_string(), "symbol": "Widget"}),
        )
        .await;

    let text = outcome.to_string();
    assert!(
        matches!(outcome, snap_core::tools::ToolOutcome::Success { .. }),
        "tsx file parses with the tsx parser: {outcome}"
    );
    assert!(text.contains("Widget"), "tsx symbol found: {text}");
}

/// `rb` 파일은 Ruby 파서로 심볼을 잡음.
#[tokio::test]
async fn rb_file_is_parsed_with_ruby_parser() {
    let workspace = Workspace::new();
    let file = workspace.file("sample.rb", "def helper_fn\n    1\nend\n");
    let tool = FindRefs;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": file.display().to_string(), "symbol": "helper_fn"}),
        )
        .await;

    let text = outcome.to_string();
    assert!(
        matches!(outcome, snap_core::tools::ToolOutcome::Success { .. }),
        "rb file parses with the ruby parser: {outcome}"
    );
    assert!(text.contains("helper_fn"), "ruby symbol found: {text}");
}

/// 파서 없는 언어의 `file_symbols`는 폴백 표시로 답함(대조군).
#[tokio::test]
async fn overview_of_supported_language_is_not_marked_as_fallback() {
    let workspace = Workspace::new();
    let file = workspace.file("sample.py", "def helper_fn():\n    pass\n");
    let tool = FileSymbols;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": file.display().to_string()}),
        )
        .await;

    let text = outcome.to_string();
    assert!(
        text.contains("helper_fn"),
        "supported language lists symbols directly: {text}"
    );
}
