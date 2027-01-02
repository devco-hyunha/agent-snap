//! `grep` 상한 시험. 파일당 매치 줄 상한과 긴 줄 처리를 확인함.

use serde_json::json;

use snap_core::locale::search::SEARCH_GREP_LIMIT_NOTE;
use snap_core::tools::GrepText;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::MATCH_LINES;
use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn grep_counts_matched_lines_and_lists_body() {
    let workspace = Workspace::new();
    workspace.write_file("a.txt", "alpha\nbeta\nalpha\n");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = GrepText
        .execute(&context, &json!({"pattern": "alpha"}))
        .await;

    let ToolOutcome::Success { content } = &outcome else {
        panic!("test searches folder");
    };
    assert!(
        content.contains("매치 줄 수: 2"),
        "matched line count is stated"
    );
    assert!(content.contains("a.txt"), "result states the file path");
}

#[tokio::test]
async fn grep_cuts_matches_over_file_limit() {
    let workspace = Workspace::new();
    let text = "alpha\n".repeat(MATCH_LINES);
    workspace.write_file("many.txt", &text);
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = GrepText
        .execute(&context, &json!({"pattern": "alpha", "max_matches": 3}))
        .await;

    let ToolOutcome::Success { content } = &outcome else {
        panic!("test searches folder");
    };
    let listed = content
        .lines()
        .filter(|line| line.contains("many.txt:"))
        .count();
    assert!(listed <= 3, "file limit cuts matches per file");
}

#[tokio::test]
async fn grep_omits_long_line_output() {
    let workspace = Workspace::new();
    let line = "가".repeat(2_000);
    workspace.write_file("wide.txt", &format!("{line}\n"));
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = GrepText
        .execute(&context, &json!({"pattern": "가", "max_columns": 10}))
        .await;

    let ToolOutcome::Success { content } = &outcome else {
        panic!("test searches folder");
    };
    assert!(
        content.contains(SEARCH_GREP_LIMIT_NOTE.as_str()),
        "snap note is stated"
    );
    assert!(
        !content.contains(&line),
        "long line body is not in the result"
    );
}
