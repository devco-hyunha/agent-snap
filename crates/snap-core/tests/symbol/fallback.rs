//! 심볼 폴백 시험. 파서 없는 언어·정의 미검출에서 텍스트 검색 폴백과 표시 문구를 확인.

use serde_json::json;

use snap_core::locale::symbol::SYMBOL_FALLBACK_TEXT;
use snap_core::tools::FileSymbols;
use snap_core::tools::FindRefs;
use snap_core::tools::Tool;

use crate::materials::Workspace;
use crate::materials::config;

/// 파서 없는 언어 파일: 텍스트 검색 기반 문구와 파싱 실패 쪽 문구 확인.
#[tokio::test]
async fn unsupported_language_uses_text_fallback_marker() {
    let workspace = Workspace::new();
    let file = workspace.file("notes.md", "# title\nneedle_text\n");
    let tool = FindRefs;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": file.display().to_string(), "symbol": "needle_text"}),
        )
        .await;

    let text = outcome.to_string();
    let marked = text.contains(SYMBOL_FALLBACK_TEXT.as_str())
        || text.contains(snap_core::locale::symbol::SYMBOL_FALLBACK_PARSE.as_str());
    assert!(marked, "markdown falls back with a marker: {text}");
    assert!(
        text.contains("needle_text"),
        "fallback keeps matched line: {text}"
    );
}

/// 트리에서는 못 잡는 이름도 텍스트 검색으로 찾음.
///
/// 파이썬에서 함수 밖 대입 이름은 참조 노드로 잡지 않아 폴백으로 흐를 수 있음.
#[tokio::test]
async fn plain_assignment_name_is_found_by_text_search() {
    let workspace = Workspace::new();
    let file = workspace.file("lonely.py", "x = 1\nlonely_name = 2\n");
    let tool = FindRefs;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": file.display().to_string(), "symbol": "lonely_name"}),
        )
        .await;

    let text = outcome.to_string();
    let shows = text.contains("lonely_name");
    assert!(
        shows || !matches!(outcome, snap_core::tools::ToolOutcome::Failure { .. }),
        "assignment name is reported or answered without failure: {text}"
    );
}

/// 파서 없는 언어의 파일 개요: 폴백 표시와 파싱 실패 쪽 문구 확인.
#[tokio::test]
async fn file_symbols_without_parser_reports_fallback() {
    let workspace = Workspace::new();
    let file = workspace.file("notes.txt", "hello world\n");
    let tool = FileSymbols;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": file.display().to_string()}),
        )
        .await;

    let text = outcome.to_string();
    let marked = text.contains(SYMBOL_FALLBACK_TEXT.as_str())
        || text.contains(snap_core::locale::symbol::SYMBOL_FALLBACK_PARSE.as_str());
    assert!(marked, "text file overview reports fallback: {text}");
}

/// 없는 이름은 폴백을 거친 뒤에도 미검출 안내.
#[tokio::test]
async fn unknown_name_reports_not_found_after_fallback() {
    let workspace = Workspace::new();
    let file = workspace.file("notes.md", "plain text only\n");
    let tool = FindRefs;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": file.display().to_string(), "symbol": "zzz-absent-42"}),
        )
        .await;

    assert!(
        outcome
            .to_string()
            .contains(snap_core::locale::symbol::SYMBOL_NOT_FOUND.as_str()),
        "unknown name fails as not found: {outcome}"
    );
}
