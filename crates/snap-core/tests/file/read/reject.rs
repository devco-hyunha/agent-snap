//! 읽기 상한 초과 기본 거부 시험. 안내 문구에 구간·검색을 남기는지 확인함.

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

#[tokio::test]
async fn read_rejects_default_over_line_limit() {
    let workspace = Workspace::new();
    let text = "a\n".repeat(OVER_LIMIT_LINES - 1) + "a";
    workspace.write_file("long.txt", &text);
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile
        .execute(&context, &json!({"path": "long.txt"}))
        .await;

    let ToolOutcome::Failure { reason } = &outcome else {
        panic!("test rejects over line limit");
    };
    assert!(reason.contains("offset"), "guides offset");
    assert!(reason.contains("limit"), "guides limit");
    assert!(reason.contains("grep"), "guides grep");
}

#[tokio::test]
async fn read_rejects_default_over_byte_limit() {
    let workspace = Workspace::new();
    let line = "가".repeat(64 * 1024);
    workspace.write_file("wide.txt", &line);
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile
        .execute(&context, &json!({"path": "wide.txt"}))
        .await;

    let ToolOutcome::Failure { reason } = &outcome else {
        panic!("test rejects over byte limit");
    };
    assert!(reason.contains("offset"), "guides offset");
    assert!(reason.contains("limit"), "guides limit");
    assert!(reason.contains("grep"), "guides grep");
}
