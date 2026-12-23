//! 감시 이벤트 양쪽 배선 시험 공용 재료. 감지 하나 만들기, 배선 창구 조립, 감사 행 읽기만 둠.

use std::sync::Arc;

use snap_core::monitor::DetectionCategory;
use snap_core::monitor::DetectionHit;
use snap_core::monitor::DetectionSignal;
use snap_core::monitor::MonitorEventSink;
use snap_core::server::audit::MonitorBroadcaster;
use snap_core::server::stream::LiveBoard;

use crate::audit_materials::audit_lines_at;
use crate::audit_materials::audit_path;
use crate::audit_materials::recorder_at;
use crate::workspace::Workspace;

/// 확인에 쓰는 세션 식별 값.
pub const SESSION_ID: &str = "sess-monitor";

/// 언어 혼합 감지 하나. 범주와 규칙 이름만 확인에 씀.
#[must_use]
pub fn language_mix_hit() -> DetectionHit {
    DetectionHit {
        category: DetectionCategory::LanguageMix,
        signal: DetectionSignal::Free("한자".to_owned()),
        evidence: "문장 조각".to_owned(),
        rule: "language-mix".to_owned(),
        measured: None,
    }
}

/// 감시 창구 하나를 만들고 실시간 자리·감사 자리를 함께 돌려줌.
#[allow(clippy::type_complexity)]
#[must_use]
pub fn broadcaster_of(ws: &Workspace) -> (Arc<LiveBoard>, MonitorBroadcaster) {
    let board = Arc::new(LiveBoard::new());
    let broadcaster = MonitorBroadcaster::new(
        Arc::clone(&board),
        SESSION_ID.to_owned(),
        recorder_at(ws, SESSION_ID),
    );
    (board, broadcaster)
}

/// 감지 하나를 창구에 넘김. 실패하면 그 자체가 결함이라 즉시 멈춤.
#[allow(clippy::expect_used)] // 시험 재료 확인. 실패하면 그 자체가 결함이다.
pub fn send_detection<S: MonitorEventSink + ?Sized>(sink: &S, hit: &DetectionHit) {
    sink.record(snap_core::monitor::MonitorEvent::Detection(hit))
        .expect("recording succeeds");
}

/// 창구가 남긴 감사 행 목록.
#[must_use]
pub fn audit_lines_of(ws: &Workspace) -> Vec<serde_json::Value> {
    audit_lines_at(&audit_path(ws, SESSION_ID))
}

/// 실시간 자리에 쌓인 이벤트 이름 목록.
#[must_use]
pub fn event_names(board: &LiveBoard, session_id: &str) -> Vec<&'static str> {
    board
        .snapshot(session_id)
        .iter()
        .map(snap_core::server::stream::name_of)
        .collect()
}
