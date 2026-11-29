//! T1 시험: 도구 컨텍스트 필드 책임. 주입한 작업 폴더가 그대로 자리하는지 확인.

use snap_core::tools::ToolContext;

use crate::materials::approver;
use crate::materials::config;
use crate::materials::test_dir;

#[test]
fn context_keeps_injected_working_dir() {
    let working_dir = test_dir();
    let config = config();
    let approver = approver();
    let context = ToolContext::new(working_dir.as_path(), &config, &approver);

    assert_eq!(
        context.working_dir,
        working_dir.as_path(),
        "context keeps working dir"
    );
}
