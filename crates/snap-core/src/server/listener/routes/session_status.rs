//! 세션 목록 실시간 상태(`idle`·`running`·`waiting_approval`) 및 이어가기 창 크기 보강.

use crate::agent::chat::config_window;
use crate::server::listener::routes::state::AppState;
use crate::server::listener::routes::turn_guard::is_turn_active;
use crate::server::session::RouteBody;

/// 세션 목록 응답 각 항목에 실시간 승인 대기·실행 중 상태를 채움.
pub(super) fn fill_session_statuses(state: &AppState, body: &mut Option<RouteBody>) {
    let Some(RouteBody::Listed(listed)) = body else {
        return;
    };
    for item in &mut listed.sessions {
        let status = if state.board.first_pending_of(&item.id).is_some() {
            "waiting_approval"
        } else if is_turn_active(&item.id) {
            "running"
        } else {
            "idle"
        };
        item.status = Some(status.to_owned());
    }
}

/// 이어가기 응답에 현재 설정의 컨텍스트 창 크기를 채움.
pub(super) fn fill_continue_window(state: &AppState, body: &mut Option<RouteBody>) {
    if let Some(RouteBody::Continued(cont)) = body {
        cont.context_window = Some(config_window(&state.config));
    }
}
