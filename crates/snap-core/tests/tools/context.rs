//! 도구 컨텍스트 필드 시험. 주입한 작업 폴더·승인 표식 소비를 확인.

use snap_core::tools::ToolContext;
use snap_core::tools::background::BackgroundList;
use tokio_util::sync::CancellationToken;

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
    let background = BackgroundList::new();
    let context = ToolContext::new(
        working_dir.as_path(),
        config_dir.as_path(),
        &config,
        &approver,
        CancellationToken::new(),
        &background,
    );

    assert_eq!(
        context.working_dir,
        working_dir.as_path(),
        "context keeps working dir"
    );
}

#[test]
fn approval_mark_consumes_on_take() {
    let working_dir = test_dir();
    let config_dir = test_config_dir();
    let config = config();
    let approver = approver();
    let background = BackgroundList::new();
    let context = ToolContext::new(
        working_dir.as_path(),
        config_dir.as_path(),
        &config,
        &approver,
        CancellationToken::new(),
        &background,
    );

    context.set_approval_mark();
    assert!(context.take_approval_mark(), "take consumes the mark");
    assert!(
        !context.take_approval_mark(),
        "second take has no mark to consume"
    );
}
