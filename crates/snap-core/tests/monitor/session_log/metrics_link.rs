//! 04 지표 연결 확인. 이벤트가 04 세션 파일과 같은 자리에 남고 턴 지표 계산과 함께 읽히는지 본다.

use snap_core::monitor::CorrectionMode;
use snap_core::monitor::CorrectionOutcome;
use snap_core::monitor::SessionEventLine;
use snap_core::monitor::SessionEventLog;
use snap_core::session::RecordRedactor;
use snap_core::session::append_turn;
use snap_core::session::resume_session;
use snap_core::session::session_file_in;

use crate::materials::drift_hit;

/// 이벤트가 04 세션 파일 경로에 그대로 덧붙는지 확인. 같은 파일을 두고 지표를 읽는다.
#[test]
fn events_land_on_the_same_path_the_metrics_read() {
    let workspace = tempfile::tempdir().expect("test makes temp dir");
    let session_path = session_file_in(workspace.path(), "sess-link");
    let log = SessionEventLog::new(
        session_path.clone(),
        CorrectionMode::DetectOnly,
        RecordRedactor::new(),
    );

    log.record_detection(&drift_hit())
        .expect("append detection");
    log.record_correction(&drift_hit(), CorrectionOutcome::Applied(1))
        .expect("append correction");

    let text = std::fs::read_to_string(&session_path).expect("test reads session file");
    let kinds: Vec<String> = text
        .lines()
        .map(|line| {
            let parsed: SessionEventLine = serde_json::from_str(line).expect("test parses");
            format!("{}:{}", parsed.kind, parsed.mode)
        })
        .collect();
    assert_eq!(
        kinds,
        vec!["detect:detect-only", "correct:detect-only"],
        "04 세션 파일 경로에 이벤트가 순서대로 남음"
    );
}

/// 이벤트 줄이 세션 파일에 있어도 04 턴 지표 계산을 방해하지 않는지 확인.
/// 이어 가기는 턴 형식이 아닌 줄을 건너뛰고 이유를 밝힘(04 관행).
#[test]
fn turn_metrics_still_work_with_event_lines_present() {
    let workspace = tempfile::tempdir().expect("test makes temp dir");
    let session_path = session_file_in(workspace.path(), "sess-turns");
    append_turn(
        workspace.path(),
        "sess-turns",
        &crate::workspace::turn(1, "질문", "답변"),
    )
    .expect("append turn");
    // 턴 기록과 이벤트가 같은 파일에 섞이는 흐름을 확인한다.

    let log = SessionEventLog::new(
        session_path,
        CorrectionMode::DetectOnly,
        RecordRedactor::new(),
    );
    log.record_detection(&drift_hit())
        .expect("append detection");

    let resumed = resume_session(workspace.path(), "sess-turns").expect("resume succeeds");
    assert_eq!(resumed.turns.len(), 1, "턴 기록은 그대로 읽힘");
    assert_eq!(
        resumed.skipped_reasons.len(),
        1,
        "이벤트 줄은 형식 불일치로 건너뛰고 이유가 남음"
    );
}

/// 이벤트 줄을 사람이 다시 읽을 수 있는 json 한 줄인지 확인(왕복).
#[test]
fn event_line_round_trips_through_json() {
    let line = SessionEventLine {
        kind: "correct".to_owned(),
        category: "language-mix".to_owned(),
        rule: "language_mixed_foreign_script".to_owned(),
        measured: Some("12/100".to_owned()),
        evidence: "표제어 漢字だ 마다".to_owned(),
        mode: "detect-and-correct".to_owned(),
        attempt: Some(3),
        limit_exceeded: true,
    };

    let text = serde_json::to_string(&line).expect("test serializes line");
    let back: SessionEventLine = serde_json::from_str(&text).expect("test deserializes line");
    assert_eq!(back, line, "왕복 후 값이 그대로 있음");
}
