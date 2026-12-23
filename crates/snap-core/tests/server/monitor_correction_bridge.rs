//! 교정 이벤트의 양쪽 남김 확인. 감지 한 줄과 교정 결과 한 줄이 감사 파일에 남고
//! 스트림에는 감지 하나만 가며, 상한 초과가 따로 이름으로 남는지 본다.

use snap_core::monitor::CorrectionOutcome;
use snap_core::monitor::MonitorEvent;
use snap_core::monitor::MonitorEventSink;

use crate::monitor_stream_materials::audit_lines_of;
use crate::monitor_stream_materials::broadcaster_of;
use crate::monitor_stream_materials::language_mix_hit;
use crate::workspace::workspace;

/// 교정 이벤트는 감지 한 줄과 교정 결과 한 줄을 감사 파일에 남김. 스트림에는 감지 하나만 감.
#[test]
fn correction_records_both_the_detection_and_the_outcome() {
    let ws = workspace();
    let (board, broadcaster) = broadcaster_of(&ws);
    let hit = language_mix_hit();

    broadcaster
        .record(MonitorEvent::Correction {
            hit: &hit,
            outcome: CorrectionOutcome::Applied(2),
        })
        .expect("recording succeeds");

    let lines = audit_lines_of(&ws);
    assert_eq!(lines.len(), 2, "detection and outcome each take a line");
    assert_eq!(lines[0]["state"], "language-mix");
    assert_eq!(lines[1]["state"], "corrected");
    assert_eq!(
        board
            .snapshot(crate::monitor_stream_materials::SESSION_ID)
            .len(),
        1,
        "the stream takes the detection only"
    );
}

/// 교정 상한 초과는 감사 파일에 상한 상태 이름으로 남음.
#[test]
fn correction_limit_exceeded_is_named_in_the_audit_file() {
    let ws = workspace();
    let (_board, broadcaster) = broadcaster_of(&ws);
    let hit = language_mix_hit();

    broadcaster
        .record(MonitorEvent::Correction {
            hit: &hit,
            outcome: CorrectionOutcome::LimitExceeded,
        })
        .expect("recording succeeds");

    let lines = audit_lines_of(&ws);
    assert_eq!(
        lines[1]["state"], "correction-limit",
        "the limit overrun gets its own state name"
    );
}
