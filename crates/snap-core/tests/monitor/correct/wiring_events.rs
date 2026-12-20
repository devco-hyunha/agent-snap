//! 교정 배선 감시체(`CorrectionWiring`)의 세션 로그 이벤트 배선 시험.
//! 감지·교정 이벤트가 프로덕션과 같은 창구(기록기+세션 파일 경로)로 전달되는지 확인.

use std::sync::Arc;
use std::sync::Mutex;

use snap_core::config::MonitorSettings;
use snap_core::llm::ChunkDelta;
use snap_core::llm::FieldText;
use snap_core::monitor::BreakFlag;
use snap_core::monitor::BreakFlagHandle;
use snap_core::monitor::CompositeMonitor;
use snap_core::monitor::CorrectionHandler;
use snap_core::monitor::CorrectionLoop;
use snap_core::monitor::CorrectionMode;
use snap_core::monitor::CorrectionOutcome;
use snap_core::monitor::CorrectionWiring;
use snap_core::monitor::Detection;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::LimitExceededFlag;
use snap_core::monitor::Monitor;
use snap_core::monitor::MonitorEvent;
use snap_core::monitor::MonitorEventSink;
use snap_core::monitor::chunk_monitor_set;

/// 언어 혼합 감시 표식. 프로덕션 조합의 언어 혼합 감시체가 이 표식을 보고 감지로 답함.
const OFFENDING_MARK: &str = "한자 漢字";

/// 이벤트 종류·회차를 잠금 손에 모으는 창구.
#[derive(Default)]
struct CollectingSink {
    /// 모은 이벤트 종류·회차 목록.
    seen: Mutex<Vec<Collected>>,
}

/// 모은 이벤트 하나. 종류와 교정 회차만 담음.
#[derive(Debug, PartialEq, Eq)]
struct Collected {
    /// 감지 이벤트인지 교정 이벤트인지.
    kind: Kind,

    /// 교정 이벤트의 시도 회차. 감지 이벤트는 없음.
    attempt: Option<u32>,
}

/// 이벤트 종류.
#[derive(Debug, PartialEq, Eq)]
enum Kind {
    /// 감지 이벤트.
    Detection,

    /// 교정 이벤트.
    Correction,
}

impl MonitorEventSink for CollectingSink {
    /// 이벤트 종류·회차를 목록에 모음.
    fn record(&self, event: MonitorEvent<'_>) -> Result<(), snap_core::monitor::SessionLogError> {
        match event {
            MonitorEvent::Detection(_) => self
                .seen
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .push(Collected {
                    kind: Kind::Detection,
                    attempt: None,
                }),
            MonitorEvent::Correction { outcome, .. } => {
                let attempt = match outcome {
                    CorrectionOutcome::Applied(attempt) => Some(attempt),
                    CorrectionOutcome::LimitExceeded => None,
                };
                self.seen
                    .lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .push(Collected {
                        kind: Kind::Correction,
                        attempt,
                    });
            }
        }
        Ok(())
    }
}

/// 본문 델타 조각 하나.
fn chunk(text: &str) -> ChunkDelta {
    ChunkDelta {
        content: FieldText::Text(text.to_owned()),
        reasoning: Vec::new(),
        tool_calls: Vec::new(),
        unknown_fields: Default::default(),
        usage: None,
        finish_reason: None,
    }
}

/// 항상 성공(참)으로 답하는 전략 콜백.
fn always_ok() -> CorrectionHandler {
    Arc::new(|_| true)
}

/// 빈 끊기 표시 손 하나. 이벤트 확인 시험에서는 표시를 세우지 않아도 됨.
fn fresh_break_flag() -> BreakFlagHandle {
    Arc::new(BreakFlag::new())
}

/// 프로덕션 청크 조합에 표식이들면 감지하고, 이벤트 창구로 이벤트가 도착함을 확인.
#[test]
fn detection_reaches_the_event_sink() {
    let sink = Arc::new(CollectingSink::default());
    let mut wiring = CorrectionWiring::new(
        Box::new(chunk_monitor_set(&MonitorSettings::default().rules)),
        CorrectionLoop::new(CorrectionMode::DetectOnly),
        always_ok(),
        Arc::new(LimitExceededFlag::new()),
        fresh_break_flag(),
        Arc::clone(&sink) as Arc<dyn MonitorEventSink>,
    );

    let detected = wiring.on_chunk(&chunk("감사합니다 漢字로 씁니다"));

    assert!(
        matches!(detected, Detection::Found(_)),
        "프로덕션 조합은 언어 혼합을 감지함"
    );
    let seen = sink.seen.lock().unwrap_or_else(|error| error.into_inner());
    assert_eq!(
        *seen,
        vec![Collected {
            kind: Kind::Detection,
            attempt: None
        }],
        "감지 1건은 감지 이벤트 1건으로 창구에 도달"
    );
}

/// 자동 모드: 전략이 끝내 실패하면 상한 초과 교정 이벤트가 창구에 도달하고 초과 표시가 남음.
#[test]
fn limit_exceeded_reaches_the_event_sink() {
    let limit = Arc::new(LimitExceededFlag::new());
    let sink = Arc::new(CollectingSink::default());
    let handler: CorrectionHandler = Arc::new(|_| false);
    let mut wiring = CorrectionWiring::new(
        Box::new(chunk_monitor_set(&MonitorSettings::default().rules)),
        CorrectionLoop::with_limit(CorrectionMode::DetectAndCorrect, 2),
        handler,
        Arc::clone(&limit),
        fresh_break_flag(),
        Arc::clone(&sink) as Arc<dyn MonitorEventSink>,
    );

    wiring.on_chunk(&chunk(OFFENDING_MARK));

    let seen = sink.seen.lock().unwrap_or_else(|error| error.into_inner());
    assert_eq!(
        *seen,
        vec![Collected {
            kind: Kind::Correction,
            attempt: None
        }],
        "상한 초과는 초과 표시만 싣는 교정 이벤트 1건"
    );
    assert!(limit.raised(), "상한 초과 표시가 남음");
}

/// 자동 모드: 전략이 성공하면 적용 회차가 담긴 교정 이벤트가 창구에 도달함.
#[test]
fn applied_correction_carries_its_attempt() {
    let sink = Arc::new(CollectingSink::default());
    let handler: CorrectionHandler = Arc::new(|_| true);
    let mut wiring = CorrectionWiring::new(
        Box::new(chunk_monitor_set(&MonitorSettings::default().rules)),
        CorrectionLoop::new(CorrectionMode::DetectAndCorrect),
        handler,
        Arc::new(LimitExceededFlag::new()),
        fresh_break_flag(),
        Arc::clone(&sink) as Arc<dyn MonitorEventSink>,
    );

    wiring.on_chunk(&chunk(OFFENDING_MARK));

    let seen = sink.seen.lock().unwrap_or_else(|error| error.into_inner());
    assert_eq!(
        *seen,
        vec![Collected {
            kind: Kind::Correction,
            attempt: Some(1)
        }],
        "첫 시도 성공은 회차 1 교정 이벤트"
    );
}

/// 스텝 감시 경로에서도 이벤트가 같은 창구에 도달함.
#[test]
fn step_detection_reaches_the_event_sink() {
    let sink = Arc::new(CollectingSink::default());
    let mut wiring = CorrectionWiring::new(
        Box::new(step_monitor_for_sink()),
        CorrectionLoop::new(CorrectionMode::DetectOnly),
        always_ok(),
        Arc::new(LimitExceededFlag::new()),
        fresh_break_flag(),
        Arc::clone(&sink) as Arc<dyn MonitorEventSink>,
    );

    let detected = wiring.on_step("read_file", &serde_json::json!({"path": "a.txt"}));

    assert!(
        matches!(detected, Detection::Found(_)),
        "스텝 경로도 감지 결과를 내는 조합을 씀"
    );
    let seen = sink.seen.lock().unwrap_or_else(|error| error.into_inner());
    assert_eq!(seen.len(), 1, "스텝 감지 1건은 이벤트 1건으로 창구에 도달");
}

/// 완전 끄기 모드: 이벤트 창구에 아무것도 오지 않음(모드 Off에서는 이벤트도 남기지 않음).
#[test]
fn off_mode_records_nothing() {
    let sink = Arc::new(CollectingSink::default());
    let mut wiring = CorrectionWiring::new(
        Box::new(chunk_monitor_set(&MonitorSettings::default().rules)),
        CorrectionLoop::new(CorrectionMode::Off),
        always_ok(),
        Arc::new(LimitExceededFlag::new()),
        fresh_break_flag(),
        Arc::clone(&sink) as Arc<dyn MonitorEventSink>,
    );

    wiring.on_chunk(&chunk(OFFENDING_MARK));

    let seen = sink.seen.lock().unwrap_or_else(|error| error.into_inner());
    assert!(seen.is_empty(), "완전 끄기 모드: 이벤트가 창구에 오지 않음");
}

/// 감지 없음(표식 없는 델타)에서는 이벤트가 오지 않음.
#[test]
fn plain_chunk_records_nothing() {
    let sink = Arc::new(CollectingSink::default());
    let mut wiring = CorrectionWiring::new(
        Box::new(chunk_monitor_set(&MonitorSettings::default().rules)),
        CorrectionLoop::new(CorrectionMode::DetectOnly),
        always_ok(),
        Arc::new(LimitExceededFlag::new()),
        fresh_break_flag(),
        Arc::clone(&sink) as Arc<dyn MonitorEventSink>,
    );

    wiring.on_chunk(&chunk("깨끗한 본문"));

    let seen = sink.seen.lock().unwrap_or_else(|error| error.into_inner());
    assert!(seen.is_empty(), "감지 없으면 이벤트도 없음");
}

/// 프로덕션과 같은 세션 파일 경로로 이벤트가 쌓이고 세션 정본이 경로를 정함을 확인.
#[test]
fn events_land_on_the_session_path_the_metrics_read() {
    let workspace = tempfile::tempdir().expect("test makes temp dir");
    let session_path = snap_core::session::session_file_in(workspace.path(), "turn-sink");
    let settings = MonitorSettings {
        mode: CorrectionMode::DetectOnly,
        ..MonitorSettings::default()
    };
    let log = snap_core::monitor::SessionEventLog::new(
        session_path.clone(),
        settings.mode,
        snap_core::session::RecordRedactor::new(),
    );
    let sink = Arc::new(snap_core::monitor::SessionLogSink::new(log)) as Arc<dyn MonitorEventSink>;
    let mut wiring = CorrectionWiring::new(
        Box::new(chunk_monitor_set(&MonitorSettings::default().rules)),
        CorrectionLoop::new(CorrectionMode::DetectOnly),
        always_ok(),
        Arc::new(LimitExceededFlag::new()),
        fresh_break_flag(),
        Arc::clone(&sink),
    );

    wiring.on_chunk(&chunk("감사합니다 漢字로 씁니다"));

    let text = std::fs::read_to_string(&session_path).expect("test reads session file");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 1, "감지 1건은 세션 파일에 한 줄");
    let parsed: snap_core::monitor::SessionEventLine =
        serde_json::from_str(lines[0]).expect("test parses event json");
    assert_eq!(parsed.category, "language-mix", "범주 식별자");
    assert_eq!(parsed.mode, "detect-only", "모드 행");
}

/// 이벤트 실패가 대화(감시 결과 반환)를 막지 않음을 확인. 기록 실패는 표시 경로로 전파하지 않음.
#[test]
fn sink_failure_does_not_block_the_turn() {
    struct FailingSink;

    impl MonitorEventSink for FailingSink {
        /// 항상 실패를 돌려줌.
        fn record(
            &self,
            _event: MonitorEvent<'_>,
        ) -> Result<(), snap_core::monitor::SessionLogError> {
            let parsed = serde_json::from_str::<u8>("not-a-number");
            Err(snap_core::monitor::SessionLogError::Json(
                parsed.expect_err("test builds a parse failure"),
            ))
        }
    }

    let mut wiring = CorrectionWiring::new(
        Box::new(chunk_monitor_set(&MonitorSettings::default().rules)),
        CorrectionLoop::new(CorrectionMode::DetectOnly),
        always_ok(),
        Arc::new(LimitExceededFlag::new()),
        fresh_break_flag(),
        Arc::new(FailingSink) as Arc<dyn MonitorEventSink>,
    );

    let detected = wiring.on_chunk(&chunk("감사합니다 漢字로 씁니다"));

    assert!(
        matches!(detected, Detection::Found(_)),
        "기록 실패가 감지 결과 반환을 막지 않음"
    );
}

/// 도구 호출을 무조건 감지하는 스텝 감시 조합. 스텝 경로 이벤트 확인 재료.
fn step_monitor_for_sink() -> CompositeMonitor {
    let mut monitor = CompositeMonitor::new();
    monitor.push(AlwaysDetectStep);
    monitor
}

/// 도구 호출 스텝을 항상 언어 혼합 감지로 답하는 감시체.
struct AlwaysDetectStep;

impl Monitor for AlwaysDetectStep {
    /// 청크 감시는 이 묶음에서 쓰지 않음.
    fn on_chunk(&mut self, _chunk: &ChunkDelta) -> Detection {
        Detection::None
    }

    /// 모든 스텝을 감지로 답함.
    fn on_step(&mut self, _tool_name: &str, _arguments: &serde_json::Value) -> Detection {
        Detection::Found(Box::new(snap_core::monitor::DetectionHit {
            category: DetectionCategory::ToolCallRepetition,
            signal: snap_core::monitor::DetectionSignal::Free("repeat".to_owned()),
            evidence: "{\"path\":\"a.txt\"}".to_owned(),
            rule: "tool_call_repeated".to_owned(),
            measured: None,
        }))
    }
}
