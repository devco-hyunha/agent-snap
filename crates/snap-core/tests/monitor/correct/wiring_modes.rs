//! 프로덕션 배선 조합 조립(`monitor_set`)의 모드별 분기 책임용 시험. 모드 3종에서 감시 조합이
//! 항상 만들어지고, 자동 모드에서만 배선 감시체가 끼어 감시 태스크까지 감지가 도달함을 확인.

use std::sync::Arc;
use std::sync::Mutex;

use snap_core::config::MonitorSettings;
use snap_core::llm::ChunkDelta;
use snap_core::llm::FieldText;
use snap_core::monitor::BreakFlag;
use snap_core::monitor::BreakFlagHandle;
use snap_core::monitor::CompositeMonitor;
use snap_core::monitor::CorrectionEvent;
use snap_core::monitor::CorrectionHandler;
use snap_core::monitor::CorrectionLoop;
use snap_core::monitor::CorrectionMode;
use snap_core::monitor::CorrectionWiring;
use snap_core::monitor::Detection;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::LimitExceededFlag;
use snap_core::monitor::Monitor;
use snap_core::monitor::MonitorWire;
use snap_core::monitor::chunk_monitor_set;

/// 언어 혼합 감시 표식. 프로덕션 조합의 언어 혼합 감시체가 이 표식을 보고 감지로 답함.
const OFFENDING_MARK: &str = "한자 漢字";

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

/// 모드별 배선 조합. 자동은 배선 감시체, 그 밖은 프로덕션 청크 조합이 항상 들어감.
enum Set {
    /// 자동 모드: 배선 감시체.
    Wiring(CorrectionWiring),
    /// 감시 조합(감지만·완전 끄기).
    Plain(CompositeMonitor),
}

/// 모드별 체제를 한 자리에서 감쌈(프로덕션 `MonitorSet`과 같은 갈래).
impl Monitor for Set {
    /// 델타 감시: 고른 체제에 이어 보냄.
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection {
        match self {
            Self::Wiring(wiring) => wiring.on_chunk(chunk),
            Self::Plain(set) => set.on_chunk(chunk),
        }
    }

    /// 스텝 감시: 고른 체제에 이어 보냄.
    fn on_step(&mut self, tool_name: &str, arguments: &serde_json::Value) -> Detection {
        match self {
            Self::Wiring(wiring) => wiring.on_step(tool_name, arguments),
            Self::Plain(set) => set.on_step(tool_name, arguments),
        }
    }
}

impl Set {
    /// 모드에 맞춰 배선 조합을 조립함(프로덕션 `monitor_set`과 같은 갈래).
    fn build(
        mode: CorrectionMode,
        max_attempts: u32,
        handler: CorrectionHandler,
        limit: Arc<LimitExceededFlag>,
    ) -> Self {
        let break_flag: BreakFlagHandle = Arc::new(BreakFlag::new());
        match mode {
            CorrectionMode::DetectAndCorrect => Self::Wiring(CorrectionWiring::new(
                Box::new(chunk_monitor_set(&MonitorSettings::default().rules)),
                CorrectionLoop::with_limit(mode, max_attempts),
                handler,
                limit,
                break_flag,
                Arc::new(QuietSink) as Arc<dyn snap_core::monitor::MonitorEventSink>,
            )),
            CorrectionMode::DetectOnly | CorrectionMode::Off => {
                Self::Plain(chunk_monitor_set(&MonitorSettings::default().rules))
            }
        }
    }
}

/// 이벤트 없는 세션 로그 창구. 이 묶음은 모드별 콜백 동작만 보므로 이벤트를 남기지 않음.
struct QuietSink;

impl snap_core::monitor::MonitorEventSink for QuietSink {
    /// 이벤트를 받지 않음.
    fn record(
        &self,
        _event: snap_core::monitor::MonitorEvent<'_>,
    ) -> Result<(), snap_core::monitor::SessionLogError> {
        Ok(())
    }
}

/// 배선 조합 모드: 프로덕션 청크 조합이 감시 태스크까지 감지를 도달시키고,
/// 자동 모드면 전략 콜백이 상한 안에서 돌고 성공하면 초과 표시가 없음.
#[tokio::test(flavor = "current_thread")]
async fn wiring_mode_reaches_loop_and_succeeds_without_limit() {
    let limit = Arc::new(LimitExceededFlag::new());
    let attempts: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
    let handler = handler_recording(Arc::clone(&attempts), true);
    let wire = MonitorWire::spawn(Set::build(
        CorrectionMode::DetectAndCorrect,
        3,
        handler,
        Arc::clone(&limit),
    ));

    wire.send(&chunk(OFFENDING_MARK));
    wire.send(&chunk("깨끗한 본문"));
    yield_to_monitor().await;

    let seen = attempts.lock().unwrap_or_else(|error| error.into_inner());
    assert_eq!(*seen, vec![1], "감지 1건에 재시도 1회, 성공하면 멈춤");
    assert!(!limit.raised(), "성공하면 상한 초과 표시가 없음");
}

/// 배선 조합 모드(감지만): 프로덕션 조합이 감지를 보되 전략 콜백은 돌지 않음.
#[tokio::test(flavor = "current_thread")]
async fn detect_only_mode_skips_correction_callback() {
    let limit = Arc::new(LimitExceededFlag::new());
    let attempts: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
    let handler = handler_recording(Arc::clone(&attempts), true);
    let wire = MonitorWire::spawn(Set::build(
        CorrectionMode::DetectOnly,
        3,
        handler,
        Arc::clone(&limit),
    ));

    wire.send(&chunk(OFFENDING_MARK));
    yield_to_monitor().await;

    assert!(
        attempts
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .is_empty(),
        "감지만 모드: 전략 콜백이 돌지 않음"
    );
    assert!(!limit.raised(), "감지만 모드: 상한 초과 표시가 없음");
}

/// 배선 조합 모드(완전 끄기): 조합 자체는 만들어지지만 배선 감시체 모드가 아니어
/// 전략 콜백도 초과 표시도 없음.
#[tokio::test(flavor = "current_thread")]
async fn off_mode_builds_set_without_correction() {
    let limit = Arc::new(LimitExceededFlag::new());
    let attempts: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
    let handler = handler_recording(Arc::clone(&attempts), true);
    let wire = MonitorWire::spawn(Set::build(
        CorrectionMode::Off,
        3,
        handler,
        Arc::clone(&limit),
    ));

    wire.send(&chunk(OFFENDING_MARK));
    yield_to_monitor().await;

    assert!(
        attempts
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .is_empty(),
        "완전 끄기 모드: 전략 콜백이 돌지 않음"
    );
    assert!(!limit.raised(), "완전 끄기 모드: 상한 초과 표시가 없음");
}

/// 배선 조합 모드: 전략이 끝내 실패하면 상한만큼 돌고 초과 표시가 남음.
#[tokio::test(flavor = "current_thread")]
async fn wiring_mode_raises_limit_when_attempts_exhausted() {
    let limit = Arc::new(LimitExceededFlag::new());
    let attempts: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
    let handler = handler_recording(Arc::clone(&attempts), false);
    let wire = MonitorWire::spawn(Set::build(
        CorrectionMode::DetectAndCorrect,
        2,
        handler,
        Arc::clone(&limit),
    ));

    wire.send(&chunk(OFFENDING_MARK));
    yield_to_monitor().await;

    let seen = attempts.lock().unwrap_or_else(|error| error.into_inner());
    assert_eq!(*seen, vec![1, 2], "상한만큼만 재시도함");
    assert!(limit.raised(), "상한 초과 표시가 남");
}

/// 배선 조합 모드: 초과 표시가 선 뒤에도 새 감지가 오면 콜백은 돌지만,
/// 콜백이 항상 거짓이라 상한을 넘으면 초과 표시가 다시 서고 재시도가 멈춤.
#[tokio::test(flavor = "current_thread")]
async fn wiring_mode_callback_stops_retrying_after_limit() {
    let limit = Arc::new(LimitExceededFlag::new());
    // 미리 초과 표시를 세워 둔다(이전 감지에서 이미 초과가 난 상태).
    limit.raise();
    let attempts: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
    let handler = handler_recording(Arc::clone(&attempts), false);
    let wire = MonitorWire::spawn(Set::build(
        CorrectionMode::DetectAndCorrect,
        2,
        handler,
        Arc::clone(&limit),
    ));

    wire.send(&chunk(OFFENDING_MARK));
    yield_to_monitor().await;

    let seen = attempts.lock().unwrap_or_else(|error| error.into_inner());
    assert_eq!(*seen, vec![1, 2], "초과 뒤에도 상한만큼만 재시도하고 멈춤");
    assert!(limit.raised(), "초과 표시가 그대로 서 있음");
}

/// 회차를 목록에 모으고 성공 여부(`succeed`)를 그대로 돌려주는 전략 콜백.
fn handler_recording(attempts: Arc<Mutex<Vec<u32>>>, succeed: bool) -> CorrectionHandler {
    Arc::new(move |event: &CorrectionEvent| {
        attempts
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .push(event.attempt);
        succeed
    })
}

/// 감시 태스크가 돌 시간 확보.
async fn yield_to_monitor() {
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
}

/// 조합 감지가 언어 혼합임을 확인하는 표시(모드별 감지 도달 확인용).
#[test]
fn production_chunk_set_detects_language_mix() {
    let mut set = chunk_monitor_set(&MonitorSettings::default().rules);

    let detected = set.on_chunk(&chunk("감사합니다 漢字로 씁니다"));

    match detected {
        Detection::Found(hit) => {
            assert_eq!(
                hit.category,
                DetectionCategory::LanguageMix,
                "프로덕션 조합은 언어 혼합을 감지함"
            );
        }
        other => panic!("expected detection, got {other:?}"),
    }
}
