//! 읽기 구간 시험. `offset`·`limit`으로 고른 구간만 주는지 확인함.

use serde_json::json;

use snap_core::tools::ReadFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[test]
fn read_offset_and_limit_return_requested_range() {
    let workspace = Workspace::new();
    workspace.write_file("range.txt", "1\n2\n3\n4\n5");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile.execute(
        &context,
        &json!({"path": "range.txt", "offset": "3", "limit": "2"}),
    );

    assert_eq!(
        outcome,
        ToolOutcome::Success {
            content: "3\n4".to_owned()
        },
        "offset and limit pick the range"
    );
}

#[test]
fn read_offset_and_limit_accept_numbers() {
    let workspace = Workspace::new();
    workspace.write_file("numbers.txt", "1\n2\n3\n4\n5");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile.execute(
        &context,
        &json!({"path": "numbers.txt", "offset": 2, "limit": 3}),
    );

    assert_eq!(
        outcome,
        ToolOutcome::Success {
            content: "2\n3\n4".to_owned()
        },
        "number arguments pick the range"
    );
}
