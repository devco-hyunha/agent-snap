//! Axum 라우터 조립. 상태 타입과 도메인별 핸들러 및 CORS 미들웨어 연결.

mod approval;
mod checkpoint;
mod checkpoint_types;
pub(crate) mod compact;
mod compact_helpers;
pub(crate) mod cors;
mod diff_revert;
mod diff_revert_types;
mod helpers;
mod host_guard;
mod interrupt;
mod models;
mod models_types;
mod panel;
mod queue;
mod queue_flush;
mod queue_flush_run;
mod queue_flush_types;
mod runtime_settings;
mod session;
mod session_extra;
mod session_extra_types;
mod session_scope;
mod session_status;
mod settings;
mod side;
mod state;
mod stream;
mod turn;
mod turn_guard;
mod usage;
mod workspace;
mod workspace_types;

use axum::Router;
use axum::middleware::from_fn;
use axum::routing::delete;
use axum::routing::get;
use axum::routing::patch;
use axum::routing::post;
use axum::routing::put;

use crate::consts::server as paths;
use crate::server::terminal::bridge::terminal_ws_route;

pub use runtime_settings::RuntimeSettingsBoard;
pub use state::AppState;

/// 요청 상태를 받는 전체 Axum 라우터 조립.
pub fn make_router() -> Router<AppState> {
    Router::<AppState>::new()
        .route(paths::SESSION_ROUTE_PATH, get(session::session_handler))
        .route(paths::CONTINUE_ROUTE_PATH, post(session::continue_handler))
        .route(paths::SESSION_LIST_ROUTE_PATH, get(session::list_handler))
        .route(
            paths::SESSION_CREATE_ROUTE_PATH,
            post(session::create_handler),
        )
        .route(paths::TURN_ROUTE_PATH, post(turn::turn_handler))
        .route(paths::TURN_ASYNC_ROUTE_PATH, post(turn::turn_async_handler))
        .route(paths::STREAM_ROUTE_PATH, get(stream::stream_handler))
        .route(
            paths::LIVE_STREAM_ROUTE_PATH,
            get(stream::live_stream_handler),
        )
        .route(paths::WAITING_ROUTE_PATH, get(approval::waiting_handler))
        .route(paths::DECISION_ROUTE_PATH, post(approval::decision_handler))
        .route(
            paths::SESSION_APPROVAL_ROUTE_PATH,
            post(approval::session_approval_handler),
        )
        .route(
            paths::SESSION_INTERRUPT_ROUTE_PATH,
            post(interrupt::interrupt_handler),
        )
        .route(paths::SESSION_QUEUE_ROUTE_PATH, post(queue::queue_handler))
        .route(
            paths::SESSION_QUEUE_ITEM_ROUTE_PATH,
            put(queue::queue_update_handler),
        )
        .route(
            paths::SESSION_QUEUE_ITEM_ROUTE_PATH,
            delete(queue::queue_delete_handler),
        )
        .route(
            paths::SESSION_QUEUE_FLUSH_ROUTE_PATH,
            post(queue_flush::queue_flush_handler),
        )
        .route(
            paths::APPROVALS_LIST_ROUTE_PATH,
            get(approval::waiting_handler),
        )
        .route(
            paths::SESSION_ARCHIVED_LIST_ROUTE_PATH,
            get(session_extra::archived_list_handler),
        )
        .route(
            paths::SESSION_RESTORE_ROUTE_PATH,
            post(session_extra::restore_archived_handler),
        )
        .route(
            paths::SESSION_FORK_ROUTE_PATH,
            post(session_extra::fork_session_handler),
        )
        .route(
            paths::SESSION_COMPACT_ROUTE_PATH,
            post(compact::compact_session_handler),
        )
        .route(
            paths::SESSION_USAGE_ROUTE_PATH,
            get(usage::session_usage_handler),
        )
        .route(
            paths::SESSION_RENAME_ROUTE_PATH,
            patch(session::rename_handler),
        )
        .route(
            paths::SESSION_ARCHIVE_ROUTE_PATH,
            delete(session::archive_handler),
        )
        .route(
            paths::SETTINGS_READ_ROUTE_PATH,
            get(settings::read_settings_handler),
        )
        .route(
            paths::SETTINGS_WRITE_ROUTE_PATH,
            post(settings::write_settings_handler),
        )
        .route(
            paths::MODELS_LIST_ROUTE_PATH,
            get(models::list_models_handler),
        )
        .route(
            paths::CHECKPOINT_LIST_ROUTE_PATH,
            get(checkpoint::list_checkpoints_handler),
        )
        .route(
            paths::CHECKPOINT_RESTORE_ROUTE_PATH,
            post(checkpoint::restore_checkpoint_handler),
        )
        .route(
            paths::WORKSPACE_ROUTE_PATH,
            get(workspace::workspace_handler).post(workspace::switch_workspace_handler),
        )
        .route(paths::TERMINAL_WS_ROUTE_PATH, get(terminal_ws_route))
        .route(paths::FILES_ROUTE_PATH, get(panel::files_handler))
        .route(paths::DIFF_ROUTE_PATH, get(panel::diff_handler))
        .route(
            paths::DIFF_REVERT_ROUTE_PATH,
            post(diff_revert::revert_diff_handler),
        )
        .route(
            paths::COMMENTS_ROUTE_PATH,
            get(panel::comments_list_handler),
        )
        .route(
            paths::COMMENTS_ROUTE_PATH,
            post(panel::comments_post_handler),
        )
        .route(paths::SIDE_CHAT_ROUTE_PATH, get(side::side_get_handler))
        .route(paths::SIDE_CHAT_ROUTE_PATH, post(side::side_post_handler))
        .layer(from_fn(cors::allow_origin_middleware))
        .layer(from_fn(host_guard::host_guard_middleware))
}
