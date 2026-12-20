//! 교정 이벤트 기록 확인. 모드 행·시도 회차·상한 초과 표시가 참인지 확인.

use snap_core::monitor::CorrectionMode;
use snap_core::monitor::CorrectionOutcome;
use snap_core::monitor::EVENT_KIND_CORRECT;
use snap_core::monitor::SessionEventLine;
use snap_core::monitor::SessionEventLog;
use snap_core::monitor::outcome_of;
use snap_core::session::RecordRedactor;

use crate::materials::drift_hit;
use crate::session_log::materials::session_log_path;

/// 교정 이벤트가 시도 회차와 함께 남는지 확인.
#[test]
fn correction_event_carries_attempt() {
    let path = session_log_path("correct-attempt");
    let log = SessionEventLog::new(
        path.clone(),
        CorrectionMode::DetectAndCorrect,
        RecordRedactor::new(),
    );
    let hit = drift_hit();

    log.record_correction(&hit, CorrectionOutcome::Applied(2))
        .expect("append succeeds");

    let text = std::fs::read_to_string(&path).expect("test reads session log");
    let line: SessionEventLine = serde_json::from_str(text.trim()).expect("test parses event json");
    assert_eq!(line.kind, EVENT_KIND_CORRECT, "교정 이벤트 종류");
    assert_eq!(line.attempt, Some(2), "시도 회차");
    assert_eq!(line.mode, "detect-and-correct", "모드 행");
    assert!(!line.limit_exceeded, "성공 이벤트는 초과 표시 없음");
    let _ = std::fs::remove_file(&path);
}

/// 상한 초과 이벤트가 초과 표시만 싣고 남는지 확인.
#[test]
fn limit_exceeded_event_marks_the_stop() {
    let path = session_log_path("correct-limit");
    let log = SessionEventLog::new(
        path.clone(),
        CorrectionMode::DetectAndCorrect,
        RecordRedactor::new(),
    );
    let hit = drift_hit();

    log.record_correction(&hit, CorrectionOutcome::LimitExceeded)
        .expect("append succeeds");

    let text = std::fs::read_to_string(&path).expect("test reads session log");
    let line: SessionEventLine = serde_json::from_str(text.trim()).expect("test parses event json");
    assert!(line.limit_exceeded, "상한 초과 표시가 참");
    assert_eq!(line.attempt, None, "초과 이벤트는 시도 회차 없음");
    let _ = std::fs::remove_file(&path);
}

/// 감지만 모드에서도 교정 이벤트에 모드 행이 남는지 확인.
#[test]
fn detect_only_mode_is_recorded_on_events() {
    let path = session_log_path("correct-mode-row");
    let log = SessionEventLog::new(
        path.clone(),
        CorrectionMode::DetectOnly,
        RecordRedactor::new(),
    );
    let hit = drift_hit();

    log.record_detection(&hit).expect("append detection");
    log.record_correction(&hit, CorrectionOutcome::Applied(1))
        .expect("append correction");

    let text = std::fs::read_to_string(&path).expect("test reads session log");
    let modes: Vec<String> = text
        .lines()
        .map(|line| {
            let parsed: SessionEventLine = serde_json::from_str(line).expect("test parses");
            parsed.mode
        })
        .collect();
    assert_eq!(
        modes,
        vec!["detect-only", "detect-only"],
        "모든 이벤트에 모드 행이 참"
    );
    let _ = std::fs::remove_file(&path);
}

/// 교정 루프 오류가 결과로 낮아지는지 확인. 상한 초과만 결과로 표현 가능.
#[test]
fn correction_error_lowers_to_outcome() {
    let error = snap_core::monitor::CorrectionError::LimitExceeded;

    assert_eq!(
        outcome_of(error),
        CorrectionOutcome::LimitExceeded,
        "상한 초과 오류는 초과 결과"
    );
}
