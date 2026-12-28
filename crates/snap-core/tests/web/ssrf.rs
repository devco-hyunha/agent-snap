//! 웹 읽기 도구 SSRF 차단 시험. 루프백·사설·링크로컬·IPv6 ULA/금지 스킴 차단 확인.

use serde_json::json;

use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WebFetch;

use crate::materials::Workspace;
use crate::materials::config;

/// SSRF: 루프백·사설·링크로컬·IPv6 ULA/링크로컬 주소는 차단됨.
#[tokio::test]
async fn web_fetch_blocks_ssrf_targets() {
    let workspace = Workspace::new();
    let tool = WebFetch;
    let cfg = config();
    let ctx = workspace.context(&cfg, &crate::approver::AllowAll);
    for blocked in [
        "http://127.0.0.1:80/",
        "http://[::1]:80/",
        "http://localhost/",
        "http://10.0.0.1/",
        "http://172.16.0.1/",
        "http://192.168.1.1/",
        "http://169.254.169.254/latest/meta-data/",
        "http://[fc00::1]/",
        "http://[fe80::1]/",
        "file:///etc/passwd",
    ] {
        let outcome = tool.execute(&ctx, &json!({"url": blocked})).await;
        assert!(
            matches!(outcome, ToolOutcome::Failure { .. }),
            "expected SSRF block for {blocked}, got {outcome:?}"
        );
    }
}
