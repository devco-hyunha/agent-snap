//! 이번 턴용 세션 ID와 이벤트 세션 로그 창구 조립. 세션 경로 정본은 코어 `session`이 맡음.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use snap_core::config::MonitorSettings;
use snap_core::monitor::MonitorEventSink;
use snap_core::monitor::NoEventSink;
use snap_core::monitor::SessionEventLog;
use snap_core::monitor::SessionLogSink;
use snap_core::session::RecordRedactor;
use snap_core::session::session_file_in;

/// 이번 턴용 세션 ID 접두. 세션 파일 이름 `<접두><타임스탬프>-<순번>.jsonl`에 씀.
const TURN_SESSION_PREFIX: &str = "turn-";

/// 실행 중 만든 세션 ID 순번 세기. 같은 밀리초에 만든 ID도 순번으로 겹치지 않음.
static SESSION_SEQ: AtomicU32 = AtomicU32::new(0);

/// 이번 턴용 세션 ID 하나를 만듦. 값은 지금 시각 밀리초에 실행 안 순번을 붙여 매 ID가 서로 다름.
#[must_use]
pub fn turn_session_id() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let seq = SESSION_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{TURN_SESSION_PREFIX}{millis}-{seq}")
}

/// 모드에 맞춰 이번 턴의 이벤트 세션 로그 창구를 조립. 감시가 안 도는 상태(꺼짐+모드)는 이벤트 없는 창구.
/// 감시가 도는 모드는 이번 턴 세션 파일 경로에 기록기를 이어 붙임(경로 정본은 코어 `session`).
/// 감시가 도는지 판정 정본은 `MonitorSettings::monitoring_active`(켜짐+모드)로, 델타 경로와 같은 기준.
#[must_use]
pub fn turn_event_log(
    settings: &MonitorSettings,
    working_dir: &Path,
    session_id: &str,
) -> Arc<dyn MonitorEventSink> {
    if !settings.monitoring_active() {
        return Arc::new(NoEventSink);
    }
    let path = session_file_in(working_dir, session_id);
    let log = SessionEventLog::new(path, settings.mode, RecordRedactor::new());
    Arc::new(SessionLogSink::new(log))
}
