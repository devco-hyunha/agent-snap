//! interrupt 라우트 진입. `POST` 멈춤 요청을 받아 가드를 거친 뒤 세션에 interrupt 표시를 세움.
//! 확인 순서: 토큰 인증 → 접근 범위 → interrupt 표시 → 멈춘 지점 저장 → 실시간 멈춤 이벤트.
//! 세션은 종료하지 않음(실행 멈춤과 상태 저장만).

use std::path::Path;

use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::interrupt_reject::status_of;
use crate::server::session::interrupt_types::InterruptContext;
use crate::server::session::interrupt_types::InterruptOutcome;
use crate::server::session::interrupt_types::InterruptRejection;
use crate::server::session::rejection::Rejection;
use crate::server::stream::live_contract::LiveEvent;
use crate::session::interrupt_mark::write_interrupt_mark;

/// interrupt 라우트. 토큰 인증·접근 범위 뒤 interrupt 표시를 세우고 멈춘 지점을 저장함.
/// 표시를 세우면 실행 중인 턴의 취소 토큰이 함께 발동하고 승인 대기도 멈춤(판정은 `turn_run`·`approver`).
pub fn interrupt_route(
    context: &InterruptContext<'_>,
    header_value: Option<&str>,
    session_id: &str,
    project_dir: &Path,
) -> InterruptOutcome {
    let guarded = check_token(header_value, context.token)
        .and_then(|()| check_scope(project_dir, session_id));
    if let Err(rejection) = guarded {
        return rejected(interrupt_rejection_of(rejection));
    }
    context.interrupts.hold(session_id);
    if write_interrupt_mark(project_dir, session_id).is_err() {
        return rejected(InterruptRejection::StoreFailed);
    }
    // 스트림에 멈춤을 남김. 세션 종료가 아니라 실행 멈춤 표시.
    context.live.push(session_id, LiveEvent::TurnInterrupted);
    InterruptOutcome {
        status: 200,
        rejection: None,
    }
}

/// 세션 라우트 거부를 interrupt 거부로 옮김. interrupt 쪽에 없는 구분은 저장 실패로 맞춤.
const fn interrupt_rejection_of(rejection: Rejection) -> InterruptRejection {
    match rejection {
        Rejection::AuthRejected => InterruptRejection::AuthRejected,
        Rejection::ScopeRejected => InterruptRejection::ScopeRejected,
        Rejection::NotFound => InterruptRejection::NotFound,
        _ => InterruptRejection::StoreFailed,
    }
}

/// 거부 결과. 거부 구분별 상태 코드를 붙임.
fn rejected(rejection: InterruptRejection) -> InterruptOutcome {
    InterruptOutcome {
        status: status_of(rejection),
        rejection: Some(rejection),
    }
}
