//! 중간 지시 큐 라우트 진입. `POST` 지시 요청을 받아 가드를 거친 뒤 큐에 쌓음.
//! 확인 순서: 토큰 인증 → 접근 범위 → 본문 해석 → 큐 한도 검사 → 쌓음 → 실시간 쌓임 이벤트.
//! 큐가 가득 차면 쌓지 않고 거절 이유를 실시간 자리에 남김. 진행 중 취소를 섞지 않음.

use std::path::Path;

use crate::locale::server::QUEUE_FULL;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::queue_board::PushError;
use crate::server::session::queue_board::RemoveError;
use crate::server::session::queue_board::UpdateError;
use crate::server::session::queue_body::parse_queue_body;
use crate::server::session::queue_reject::status_of;
use crate::server::session::queue_types::QueueContext;
use crate::server::session::queue_types::QueueOutcome;
use crate::server::session::queue_types::QueueRejection;
use crate::server::session::rejection::Rejection;
use crate::server::stream::live_contract::LiveEvent;

/// 지시 라우트. 토큰 인증·접근 범위 뒤 지시를 큐 끝에 쌓고 쌓임을 실시간 자리에 남김.
/// 큐가 가득 차면 `QueueFull`로 거절하고 거절 이유를 실시간 자리에 남김. 실행은 멈추지 않음.
pub fn queue_route(
    context: &QueueContext<'_>,
    header_value: Option<&str>,
    session_id: &str,
    project_dir: &Path,
    body_text: &str,
) -> QueueOutcome {
    let guarded = check_token(header_value, context.token)
        .and_then(|()| check_scope(project_dir, session_id));
    if let Err(rejection) = guarded {
        return rejected(queue_rejection_of(rejection));
    }
    let body = match parse_queue_body(body_text) {
        Ok(body) => body,
        Err(_) => return rejected(QueueRejection::BodyRejected),
    };
    match context
        .queues
        .push(session_id, &body.message, context.depth)
    {
        Ok(()) => {
            context.live.push(session_id, LiveEvent::MessageQueued);
            QueueOutcome {
                status: 200,
                rejection: None,
                reason: None,
            }
        }
        Err(PushError::Full) => {
            // 거절 이유를 스트림 이벤트에 실어 보냄.
            context.live.push(
                session_id,
                LiveEvent::MessageRejected {
                    reason: QUEUE_FULL.to_owned(),
                },
            );
            rejected(QueueRejection::QueueFull)
        }
        Err(PushError::BoardLocked) => {
            // 잠금 실패는 한도 초과가 아니므로 이유 문구를 붙이지 않음.
            rejected(QueueRejection::BoardFailed)
        }
    }
}

/// 세션 라우트 거부를 지시 거부로 옮김. 지시 쪽에 없는 구분은 본문 거부로 맞춤.
const fn queue_rejection_of(rejection: Rejection) -> QueueRejection {
    match rejection {
        Rejection::AuthRejected => QueueRejection::AuthRejected,
        Rejection::ScopeRejected => QueueRejection::ScopeRejected,
        Rejection::NotFound => QueueRejection::NotFound,
        _ => QueueRejection::BodyRejected,
    }
}

/// 큐 지시 수정 라우트. 토큰 인증·접근 범위 뒤 해당 인덱스 지시를 새 메시지로 바꿈.
#[must_use]
pub fn queue_update_route(
    context: &QueueContext<'_>,
    header_value: Option<&str>,
    session_id: &str,
    index: usize,
    project_dir: &Path,
    body_text: &str,
) -> QueueOutcome {
    let guarded = check_token(header_value, context.token)
        .and_then(|()| check_scope(project_dir, session_id));
    if let Err(rejection) = guarded {
        return rejected(queue_rejection_of(rejection));
    }
    let body = match parse_queue_body(body_text) {
        Ok(body) => body,
        Err(_) => return rejected(QueueRejection::BodyRejected),
    };
    match context.queues.update(session_id, index, &body.message) {
        Ok(()) => QueueOutcome {
            status: 200,
            rejection: None,
            reason: None,
        },
        Err(UpdateError::IndexOutOfRange) => rejected(QueueRejection::NotFound),
        Err(UpdateError::BoardLocked) => rejected(QueueRejection::BoardFailed),
    }
}

/// 큐 지시 취소 라우트. 토큰 인증·접근 범위 뒤 해당 인덱스 지시를 큐에서 뺌.
#[must_use]
pub fn queue_delete_route(
    context: &QueueContext<'_>,
    header_value: Option<&str>,
    session_id: &str,
    index: usize,
    project_dir: &Path,
) -> QueueOutcome {
    let guarded = check_token(header_value, context.token)
        .and_then(|()| check_scope(project_dir, session_id));
    if let Err(rejection) = guarded {
        return rejected(queue_rejection_of(rejection));
    }
    match context.queues.remove(session_id, index) {
        Ok(_) => QueueOutcome {
            status: 200,
            rejection: None,
            reason: None,
        },
        Err(RemoveError::IndexOutOfRange) => rejected(QueueRejection::NotFound),
        Err(RemoveError::BoardLocked) => rejected(QueueRejection::BoardFailed),
    }
}

/// 거절 결과. 거절 구분별 상태 코드를 붙이고, 큐 초과면 이유 문구를 함께 실음.
fn rejected(rejection: QueueRejection) -> QueueOutcome {
    QueueOutcome {
        status: status_of(rejection),
        rejection: Some(rejection),
        reason: reason_of(rejection),
    }
}

/// 거절 이유 문구. 큐 초과만 문구를 싣고 그 밖은 없음.
fn reason_of(rejection: QueueRejection) -> Option<String> {
    match rejection {
        QueueRejection::QueueFull => Some(QUEUE_FULL.to_owned()),
        _ => None,
    }
}
