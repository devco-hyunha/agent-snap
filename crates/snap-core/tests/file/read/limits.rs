//! 읽기 상한 잘림 시험. 줄·바이트 상한을 넘는 본문에서 앞부분만 주는지 확인함.

use serde_json::json;

use snap_core::tools::ReadFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

/// 읽기 상한을 넘는 본문을 만드는 데 쓰는 줄 수.
const OVER_LIMIT_LINES: usize = 2_001;

#[test]
fn read_returns_whole_file_under_limits() {
    let workspace = Workspace::new();
    workspace.write_file("short.txt", "첫 줄\n둘째 줄");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile.execute(&context, &json!({"path": "short.txt"}));

    assert_eq!(
        outcome,
        ToolOutcome::Success {
            content: "첫 줄\n둘째 줄".to_owned()
        },
        "under limits returns whole file"
    );
}

#[test]
fn read_cuts_lines_over_line_limit() {
    let workspace = Workspace::new();
    let text = "a\n".repeat(OVER_LIMIT_LINES - 1) + "a";
    workspace.write_file("long.txt", &text);
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile.execute(&context, &json!({"path": "long.txt"}));

    let ToolOutcome::Truncated {
        content,
        truncated_chars,
    } = &outcome
    else {
        panic!("test cuts over line limit");
    };
    assert_eq!(
        content.split('\n').count(),
        2_000,
        "keeps only the line limit"
    );
    assert!(*truncated_chars > 0, "reports the cut char count");
}

#[test]
fn read_cuts_bytes_over_byte_limit() {
    let workspace = Workspace::new();
    let line = "가".repeat(64 * 1024);
    workspace.write_file("wide.txt", &line);
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile.execute(&context, &json!({"path": "wide.txt"}));

    let ToolOutcome::Truncated {
        content,
        truncated_chars,
    } = &outcome
    else {
        panic!("test cuts over byte limit");
    };
    assert!(content.len() <= 50 * 1024, "keeps only the byte limit");
    assert!(*truncated_chars > 0, "reports the cut char count");
}
