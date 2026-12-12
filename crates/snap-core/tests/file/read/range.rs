//! 읽기 구간 시험. `offset`·`limit` 고름과 구간 잘림 표시를 확인함.

use serde_json::json;

use snap_core::tools::ReadFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

/// 구간 요청이 줄 상한을 넘기게 만드는 줄 수.
const OVER_LIMIT_LINES: usize = 2_001;

#[tokio::test]
async fn read_offset_and_limit_return_requested_range() {
    let workspace = Workspace::new();
    workspace.write_file("range.txt", "1\n2\n3\n4\n5");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile
        .execute(
            &context,
            &json!({"path": "range.txt", "offset": "3", "limit": "2"}),
        )
        .await;

    assert_eq!(
        outcome,
        ToolOutcome::Success {
            content: "3\n4".to_owned()
        },
        "offset and limit pick the range"
    );
}

#[tokio::test]
async fn read_offset_and_limit_accept_numbers() {
    let workspace = Workspace::new();
    workspace.write_file("numbers.txt", "1\n2\n3\n4\n5");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile
        .execute(
            &context,
            &json!({"path": "numbers.txt", "offset": 2, "limit": 3}),
        )
        .await;

    assert_eq!(
        outcome,
        ToolOutcome::Success {
            content: "2\n3\n4".to_owned()
        },
        "number arguments pick the range"
    );
}

#[tokio::test]
async fn read_range_cuts_lines_over_line_limit() {
    let workspace = Workspace::new();
    let text = "a\n".repeat(OVER_LIMIT_LINES - 1) + "a";
    workspace.write_file("long.txt", &text);
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile
        .execute(
            &context,
            &json!({"path": "long.txt", "offset": 1, "limit": OVER_LIMIT_LINES}),
        )
        .await;

    let ToolOutcome::Truncated {
        content,
        truncated_chars,
    } = &outcome
    else {
        panic!("test cuts over line limit on range read");
    };
    assert_eq!(
        content.split('\n').count(),
        2_000,
        "keeps only the line limit"
    );
    assert!(*truncated_chars > 0, "reports the cut char count");
}

#[tokio::test]
async fn read_range_cuts_bytes_over_byte_limit() {
    let workspace = Workspace::new();
    let line = "가".repeat(64 * 1024);
    workspace.write_file("wide.txt", &line);
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile
        .execute(
            &context,
            &json!({"path": "wide.txt", "offset": 1, "limit": 1}),
        )
        .await;

    let ToolOutcome::Truncated {
        content,
        truncated_chars,
    } = &outcome
    else {
        panic!("test cuts over byte limit on range read");
    };
    assert!(content.len() <= 50 * 1024, "keeps only the byte limit");
    assert!(*truncated_chars > 0, "reports the cut char count");
}
