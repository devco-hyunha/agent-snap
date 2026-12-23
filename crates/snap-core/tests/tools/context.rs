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

#[test]
fn context_starts_with_empty_tool_notice() {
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

    // 구독자가 없어도 알림을 보내도 실행 경로가 막히지 않는다.
    context
        .tool_notice()
        .notify(snap_core::tools::ToolMoment::After, "list_dir");
}

#[test]
fn context_tool_notice_reaches_subscriber() {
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

    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let hook = std::sync::Arc::new({
        let seen = std::sync::Arc::clone(&seen);
        move |name: &str| seen.lock().expect("lock is held").push(name.to_owned())
    });
    context.add_tool_notice(snap_core::tools::ToolMoment::After, hook);
    context
        .tool_notice()
        .notify(snap_core::tools::ToolMoment::After, "list_dir");

    assert_eq!(
        *seen.lock().expect("lock is held"),
        vec!["list_dir".to_owned()],
        "subscriber on the context gets the tool name"
    );
}
