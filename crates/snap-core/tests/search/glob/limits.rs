//! `glob` 상한 잘림 안내 시험. 경로 상한을 넘긴 수를 안내에 세어 붙이는지 확인함.

use serde_json::json;

use snap_core::consts::search::GLOB_MAX_PATHS;
use snap_core::tools::GlobPaths;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

/// 상한을 넘긴 경로 수를 안내에 붙이는지 확인하는 시험.
///
/// 결과 본문은 글자 상한으로 잘릴 수 있어 앞부분만 보는 잘림 결과도 함께 허용함.
#[tokio::test]
async fn glob_states_omitted_count_over_path_limit() {
    let over_limit = GLOB_MAX_PATHS + 5;
    let workspace = Workspace::new();
    for index in 0..over_limit {
        workspace.write_file(&format!("item{index:04}.txt"), "본문");
    }
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = GlobPaths
        .execute(&context, &json!({"pattern": "item*.txt"}))
        .await;

    let content = match &outcome {
        ToolOutcome::Success { content } => content.as_str(),
        ToolOutcome::Truncated { content, .. } => content.as_str(),
        other => panic!("test globs over-limit folder: {other}"),
    };
    assert!(
        content.contains(&format!("경로 수: {over_limit}")),
        "total path count is stated"
    );
    assert!(
        content.contains(&format!(
            "상한을 넘어 표시하지 않은 경로 수: {}",
            over_limit - GLOB_MAX_PATHS
        )),
        "omitted count over the path limit is stated"
    );
}
