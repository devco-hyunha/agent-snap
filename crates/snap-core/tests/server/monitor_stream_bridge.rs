//! 감시 이벤트가 스트림과 감사 기록 양쪽에 남는지 확인.
//! 코어 감시 이벤트 받기 계약(`MonitorEventSink`)을 통해 한 이벤트가 두 자리에 함께 간다.
//! 교정 이벤트 확인은 `monitor_correction_bridge.rs`, 표시 경로 비차단은 `monitor_display_guard.rs`.

use snap_core::monitor::MonitorEvent;
use snap_core::monitor::MonitorEventSink;
use snap_core::monitor::NoEventSink;
use snap_core::server::stream::LiveEvent;

use crate::monitor_stream_materials::SESSION_ID;
use crate::monitor_stream_materials::audit_lines_of;
use crate::monitor_stream_materials::broadcaster_of;
use crate::monitor_stream_materials::language_mix_hit;
use crate::monitor_stream_materials::send_detection;
use crate::workspace::workspace;

/// 감지 이벤트가 스트림 자리에 `monitor_detected`로 쌓임.
#[test]
fn detection_reaches_the_live_board() {
    let ws = workspace();
    let (board, broadcaster) = broadcaster_of(&ws);

    send_detection(&broadcaster, &language_mix_hit());

    assert_eq!(
        board.snapshot(SESSION_ID),
        vec![LiveEvent::MonitorDetected {
            category: "language-mix".to_owned(),
            rule: "language-mix".to_owned(),
        }],
        "a detection shows up as one monitor_detected event"
    );
}

/// 감지 이벤트가 감사 파일에도 범주 상태 한 줄로 남음.
#[test]
fn detection_also_lands_in_the_audit_file() {
    let ws = workspace();
    let (_board, broadcaster) = broadcaster_of(&ws);

    send_detection(&broadcaster, &language_mix_hit());

    let lines = audit_lines_of(&ws);
    assert_eq!(lines.len(), 1, "one audit line per detection");
    assert_eq!(lines[0]["kind"], "state");
    assert_eq!(
        lines[0]["state"], "language-mix",
        "audit records the detected category"
    );
}

/// 다른 세션에 쌓인 감지는 이 세션 자리에 섞이지 않음.
#[test]
fn detection_stays_in_its_own_session() {
    let ws = workspace();
    let (board, broadcaster) = broadcaster_of(&ws);

    send_detection(&broadcaster, &language_mix_hit());

    assert!(
        board.snapshot("sess-other").is_empty(),
        "another session keeps nothing"
    );
}

/// 이벤트 없는 창구가 쓰이면 두 자리 모두 비어 있음(감시 꺼짐 자리).
#[test]
fn empty_sink_keeps_both_places_empty() {
    let ws = workspace();
    let (board, broadcaster) = broadcaster_of(&ws);
    let empty = NoEventSink;
    let hit = language_mix_hit();

    empty
        .record(MonitorEvent::Detection(&hit))
        .expect("empty sink accepts");

    assert!(
        board.snapshot(SESSION_ID).is_empty(),
        "the empty sink pushes nothing"
    );
    assert!(
        audit_lines_of(&ws).is_empty(),
        "the empty sink writes nothing"
    );
    drop(broadcaster);
}
