//! 감지 이벤트 기록 확인. 세션 파일에 한 줄 json으로 남고 필드가 참인지 확인.

use snap_core::monitor::CorrectionMode;
use snap_core::monitor::EVENT_KIND_DETECT;
use snap_core::monitor::SessionEventLine;
use snap_core::monitor::SessionEventLog;
use snap_core::session::RecordRedactor;

use crate::materials::drift_hit;
use crate::session_log::materials::session_log_path;
use crate::session_log::materials::tool_hit;

/// 감지 이벤트가 세션 파일에 한 줄 json으로 남고 값이 참인지 확인.
#[test]
fn detection_event_is_appended_as_one_json_line() {
    let path = session_log_path("detect-append");
    let log = SessionEventLog::new(
        path.clone(),
        CorrectionMode::DetectOnly,
        RecordRedactor::new(),
    );
    let hit = drift_hit();

    log.record_detection(&hit).expect("append succeeds");

    let text = std::fs::read_to_string(&path).expect("test reads session log");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 1, "감지 이벤트 한 건은 한 줄");
    let line: SessionEventLine = serde_json::from_str(lines[0]).expect("test parses event json");
    assert_eq!(line.kind, EVENT_KIND_DETECT, "감지 이벤트 종류");
    assert_eq!(line.category, "language-drift", "범주 식별자");
    assert_eq!(line.rule, "language_drift_ratio", "규칙 식별자");
    assert_eq!(line.measured.as_deref(), Some("9/10"), "근거 값");
    assert_eq!(line.evidence, hit.evidence, "원문 조각 그대로");
    assert_eq!(line.mode, "detect-only", "모드 행");
    assert_eq!(line.attempt, None, "감지 이벤트는 시도 회차 없음");
    assert!(!line.limit_exceeded, "감지 이벤트는 상한 초과 표시 없음");
    let _ = std::fs::remove_file(&path);
}

/// 범주가 다른 감지 이벤트도 같은 파일에 순서대로 덧붙는지 확인.
#[test]
fn multiple_detections_land_in_order() {
    let path = session_log_path("detect-order");
    let log = SessionEventLog::new(
        path.clone(),
        CorrectionMode::DetectAndCorrect,
        RecordRedactor::new(),
    );

    log.record_detection(&drift_hit()).expect("first append");
    log.record_detection(&tool_hit()).expect("second append");

    let text = std::fs::read_to_string(&path).expect("test reads session log");
    let categories: Vec<String> = text
        .lines()
        .map(|line| {
            let parsed: SessionEventLine = serde_json::from_str(line).expect("test parses");
            parsed.category
        })
        .collect();
    assert_eq!(
        categories,
        vec!["language-drift", "tool-call-repetition"],
        "기록 순서 그대로"
    );
    let _ = std::fs::remove_file(&path);
}

/// 감지 이벤트에 키 값 문자열이 남지 않는지 확인. 비밀 없는 기본 가리기로 남김.
#[test]
fn detection_event_carries_no_secret_fields() {
    let path = session_log_path("detect-no-secret");
    let log = SessionEventLog::new(
        path.clone(),
        CorrectionMode::DetectOnly,
        RecordRedactor::new(),
    );

    log.record_detection(&drift_hit()).expect("append succeeds");

    let text = std::fs::read_to_string(&path).expect("test reads session log");
    assert!(
        !text.contains("base_url") && !text.contains("api_key"),
        "키 값 필드가 없는 json만 남음"
    );
    let _ = std::fs::remove_file(&path);
}
