//! 도구 컨텍스트 필드 시험. 주입한 작업 폴더가 그대로인지 확인.

use snap_core::tools::ToolContext;

use crate::materials::config;
use crate::materials::test_config_dir;
use crate::materials::test_dir;
use crate::static_approver::approver;

#[test]
fn context_keeps_injected_working_dir() {
    let working_dir = test_dir();
    let config_dir = test_config_dir();
    let config = config();
    let approver = approver();
    let context = ToolContext::new(
        working_dir.as_path(),
        config_dir.as_path(),
        &config,
        &approver,
    );

    assert_eq!(
        context.working_dir,
        working_dir.as_path(),
        "context keeps working dir"
    );
}
