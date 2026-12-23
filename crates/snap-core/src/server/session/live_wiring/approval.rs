//! 확인 요청 실시간 배선. 확인 요청 알림을 실시간 자리에 쌓는 구독자를 단다.
//! 알림 채널 정본은 `ApprovalRequestNotice`, 구독자 수명 규칙은 `ApprovalSubscriber`가 맡음.

use std::sync::Arc;

use super::types::LiveTurnWiring;
use crate::server::approval::ApprovalSubscriber;
use crate::server::stream::live_contract::LiveEvent;

/// 확인 요청이 대기 목록에 올라갔을 때 `approval_request`를 실시간 자리에 쌓는 구독자를 단다.
/// 반환한 구독자를 `detach()`로 떼거나 값이 버려지면 알림이 멈추므로 다른 턴으로 새지 않는다.
#[must_use]
pub fn subscribe_approval(wiring: &LiveTurnWiring<'_>, session_id: &str) -> ApprovalSubscriber {
    let board = Arc::clone(wiring.board);
    let session_id = session_id.to_owned();
    ApprovalSubscriber::attach(
        wiring.approval.notice(),
        Arc::new(move |key: &str, description: &str| {
            board.push(
                &session_id,
                LiveEvent::ApprovalRequest {
                    key: key.to_owned(),
                    description: description.to_owned(),
                },
            );
        }),
    )
}
