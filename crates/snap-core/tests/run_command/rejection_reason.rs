//! 승인 거부 실행 경로 시험. 거부 사유 문구가 모델 결과에 실림.

use tokio_util::sync::CancellationToken;

use snap_core::agent::run_call;
use snap_core::locale::run::APPROVAL_CANCELLED;
use snap_core::locale::run::APPROVAL_EXPIRED;
use snap_core::locale::run::APPROVAL_MISSING;
use snap_core::locale::run::APPROVAL_REJECTED;

use crate::materials::AlwaysReject;
use crate::materials::NoReply;
use crate::materials::Workspace;
use crate::materials::command_call;
use crate::materials::command_registry;
use crate::materials::config;
use crate::materials::config_with_deadlines;
use crate::materials::context_with_approver;
use crate::materials::context_with_approver_and_cancel;
use crate::materials::context_without_approver;

#[tokio::test]
async fn rejection_reason_texts_reach_the_model() {
    let workspace = Workspace::new();
    let registry = command_registry();

    let reject_config = config();
    let reject_approver = AlwaysReject;
    let reject_context = context_with_approver(&workspace, &reject_config, &reject_approver);
    let rejected = run_call(
        &command_call("echo reject-mark"),
        &registry,
        &reject_context,
    )
    .await;
    assert!(
        rejected.contains(APPROVAL_REJECTED.as_str()),
        "rejected call carries the rejection text: {rejected}"
    );

    let expired_config = config_with_deadlines(600, 1);
    let no_reply = NoReply;
    let expired_context = context_with_approver(&workspace, &expired_config, &no_reply);
    let expired = run_call(
        &command_call("echo expired-mark"),
        &registry,
        &expired_context,
    )
    .await;
    assert!(
        expired.contains(APPROVAL_EXPIRED.as_str()),
        "expired call carries the deadline text: {expired}"
    );

    let missing_config = config();
    let missing_context = context_without_approver(&workspace, &missing_config);
    let missing = run_call(
        &command_call("echo missing-mark"),
        &registry,
        &missing_context,
    )
    .await;
    assert!(
        missing.contains(APPROVAL_MISSING.as_str()),
        "missing-approver call carries the missing text: {missing}"
    );

    let cancel = CancellationToken::new();
    cancel.cancel();
    let no_reply = NoReply;
    let cancel_config = config_with_deadlines(600, 300);
    let cancel_context =
        context_with_approver_and_cancel(&workspace, &cancel_config, &no_reply, cancel);
    let cancelled = run_call(
        &command_call("echo cancel-mark"),
        &registry,
        &cancel_context,
    )
    .await;
    assert!(
        cancelled.contains(APPROVAL_CANCELLED.as_str()),
        "cancelled call carries the cancel text: {cancelled}"
    );
}
