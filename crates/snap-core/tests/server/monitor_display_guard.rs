//! 감시가 표시 경로를 막지 않는지 확인(05 관행 계승).
//! 감시 이벤트가 쌓인 뒤에도 델타·세션 종료가 그대로 오르고, 도구 왕복이 계속 돌음을 본다.

use std::sync::Arc;

use snap_core::monitor::MonitorEvent;
use snap_core::monitor::MonitorEventSink;
use snap_core::server::audit::AuditRecorder;
use snap_core::server::audit::MonitorBroadcaster;
use snap_core::server::stream::LiveBoard;
use snap_core::server::stream::LiveEvent;
use snap_core::session::RecordRedactor;

use crate::audit_materials::BLOCKED_SESSION_ID;
use crate::monitor_stream_materials::SESSION_ID;
use crate::monitor_stream_materials::broadcaster_of;
use crate::monitor_stream_materials::event_names;
use crate::monitor_stream_materials::language_mix_hit;
use crate::monitor_stream_materials::send_detection;
use crate::workspace::workspace;

/// 감시 이벤트가 쌓인 뒤에도 델타·세션 종료가 그대로 옴(표시 경로가 막히지 않음).
#[test]
fn detection_keeps_the_display_path_open() {
    let ws = workspace();
    let (board, broadcaster) = broadcaster_of(&ws);

    send_detection(&broadcaster, &language_mix_hit());
    board.push(
        SESSION_ID,
        LiveEvent::AssistantText {
            text: "가".to_owned(),
        },
    );
    board.push(SESSION_ID, LiveEvent::SessionEnd);

    assert_eq!(
        event_names(&board, SESSION_ID),
        vec!["monitor_detected", "assistant_text", "session_end"],
        "display keeps running beside monitoring"
    );
}

/// 감사 파일 쓰기 실패가 도구 왕복을 막지 않음(쓰기 실패는 삼키는 쪽이 정본).
#[test]
fn audit_write_failure_keeps_the_turn_running() {
    let ws = workspace();
    let board = Arc::new(LiveBoard::new());
    // 세션 ID에 경로 구분을 넣어 감사 파일을 만들 수 없게 만듦(쓰기 실패를 일부러 유도).
    let audit = Arc::new(AuditRecorder::new(
        ws.dir(),
        BLOCKED_SESSION_ID,
        Arc::new(RecordRedactor::new()),
    ));
    let broadcaster = MonitorBroadcaster::new(board.clone(), SESSION_ID.to_owned(), audit);

    // 쓰기 실패가 나면 이 호출이 멈추면 안 됨(표시 경로 비차단).
    broadcaster
        .record(MonitorEvent::Detection(&language_mix_hit()))
        .expect("recording succeeds even when the audit file cannot be written");

    assert_eq!(
        event_names(&board, SESSION_ID),
        vec!["monitor_detected"],
        "the detection event still reaches the stream"
    );
}
