//! 스텝 감시-교정 배선 시험. 도구 호출 왕복 조립 지점(`record_tool_results`)이 매 호출마다 감시
//! 조합의 `on_step`을 타고, 자동 모드에서는 컨텍스트 칸으로 교정 루프·이벤트와 같은 손을 씀을 확인.

use std::sync::Arc;
use std::sync::Mutex;

use serde_json::json;
use snap_core::agent::MessageRecord;
use snap_core::agent::RecordedToolCall;
use snap_core::agent::Role;
use snap_core::agent::record_tool_results;
use snap_core::config::config_from_str;
use snap_core::consts::monitor::TOOL_REPEAT_MIN_COUNT;
use snap_core::monitor::BreakFlag;
use snap_core::monitor::CorrectionEvent;
use snap_core::monitor::CorrectionHandler;
use snap_core::monitor::Detection;
use snap_core::monitor::LimitExceededFlag;
use snap_core::monitor::Monitor;
use snap_core::monitor::MonitorEventSink;
use snap_core::monitor::StepMonitorContext;
use snap_core::monitor::step_monitor_set;
use snap_core::tools::ToolOutcome;
use snap_core::tools::ToolRegistry;
use tokio_util::sync::CancellationToken;

/// 시험용 도구 이름. 왕복 조립 경로가 감시를 타는지 볼 때 쓰는 이름.
const FAKE_TOOL: &str = "fake_tool";

/// 쓰기 없이 성공 결과만 내는 가짜 도구. 스텝 감시 경로만 타게 만드는 재료.
struct StepTool;

#[async_trait::async_trait]
impl snap_core::tools::Tool for StepTool {
    fn name(&self) -> &str {
        FAKE_TOOL
    }

    fn description(&self) -> &str {
        "시험용 스텝 감시 도구"
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({"type": "object", "properties": {"path": {"type": "string"}}})
    }

    fn executes_writes(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(
        &self,
        _context: &snap_core::tools::ToolContext<'_>,
        _arguments: &serde_json::Value,
    ) -> ToolOutcome {
        ToolOutcome::Success {
            content: "ok".to_owned(),
        }
    }
}

/// 시험용 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
fn test_config() -> snap_core::config::Config {
    config_from_str("{}", std::path::Path::new("test-wiring.jsonc")).expect("test config parses")
}

/// 시험용 가짜 승인자. 쓰기 도구가 없어 승인은 타지 않지만 컨텍스트 계약 칸.
struct NoApprove;

impl snap_core::tools::Approver for NoApprove {
    fn approve(&self, _tool_name: &str, _action: &str) -> snap_core::tools::Approval {
        snap_core::tools::Approval::Missing
    }
}

/// 왕복 조립 경로가 매 호출마다 스텝 감지에 도달하는지 확인.
/// 같은 호출이 임계값까지 이어지면 마지막 호출에서 감지가 나옴을 함께 봄.
#[tokio::test]
async fn record_tool_results_reaches_step_monitor_each_call() {
    let mut registry = ToolRegistry::new();
    registry
        .register(Box::new(StepTool))
        .expect("test registers the step tool");
    let config = test_config();
    let approver = NoApprove;
    let working_dir = std::env::temp_dir().join("snap-monitor-wiring-test");
    let _ = std::fs::create_dir_all(&working_dir);
    let background = snap_core::tools::background::BackgroundList::new();
    let context = snap_core::tools::ToolContext::new(
        working_dir.as_path(),
        working_dir.as_path(),
        &config,
        &approver,
        CancellationToken::new(),
        &background,
    );
    let mut record = MessageRecord::new();
    record.start("규범", None, "과제");

    // 경로를 탄 것과 같은 스텝을 조합에 넣으면 마지막에서 감지가 남.
    let mut monitor = step_monitor_set(&snap_core::config::MonitorRuleSettings::default());
    let value = json!({"path": "a.txt"});
    let mut detected = None;
    for _ in 0..TOOL_REPEAT_MIN_COUNT {
        let call = RecordedToolCall::new(None, FAKE_TOOL, &value.to_string());
        record_tool_results(&mut record, &[call], &registry, &context, false).await;
        detected = match monitor.on_step(FAKE_TOOL, &value) {
            Detection::None => None,
            Detection::Found(hit) => Some(hit),
        };
    }

    let results = record
        .messages()
        .iter()
        .filter(|message| message.role == Role::Tool)
        .count();
    assert_eq!(
        results, TOOL_REPEAT_MIN_COUNT,
        "호출 수만큼 도구 결과가 쌓여 경로가 돌었음"
    );
    assert!(detected.is_some(), "임계값 도달 시 감지 결과가 발생함");
}

/// 다른 호출이 섞이면 연쇄가 끊기는지 재료로 확인.
#[test]
fn interleaved_calls_break_the_streak() {
    let mut monitor = step_monitor_set(&snap_core::config::MonitorRuleSettings::default());

    let first = monitor.on_step(FAKE_TOOL, &json!({"path": "a.txt"}));
    let second = monitor.on_step(FAKE_TOOL, &json!({"path": "b.txt"}));
    let third = monitor.on_step(FAKE_TOOL, &json!({"path": "c.txt"}));

    assert!(
        matches!(
            (first, second, third),
            (Detection::None, Detection::None, Detection::None)
        ),
        "서로 다른 호출은 감지 없음"
    );
}

/// 이벤트 없는 세션 로그 창구. 이 묶음은 배선 동작만 보므로 이벤트를 남기지 않음.
struct CountingSink {
    /// 남은 이벤트 수를 잠금 손에 세움.
    seen: Arc<Mutex<u32>>,
}

impl MonitorEventSink for CountingSink {
    /// 이벤트를 하나 받아 수를 늘림.
    fn record(
        &self,
        _event: snap_core::monitor::MonitorEvent<'_>,
    ) -> Result<(), snap_core::monitor::SessionLogError> {
        *self.seen.lock().unwrap_or_else(|error| error.into_inner()) += 1;
        Ok(())
    }
}

/// 자동 모드 프로덕션 경로: 루프가 컨텍스트에 심은 감시-교정 손을 도구 왕복이 읽어
/// 감지 결과가 교정 루프·세션 로그 이벤트·재요청 감싼기 표시로 이어짐을 단정.
#[tokio::test]
async fn auto_mode_uses_context_hands_for_correction_loop() {
    let mut registry = ToolRegistry::new();
    registry
        .register(Box::new(StepTool))
        .expect("test registers the step tool");
    let config = auto_mode_config();
    let approver = NoApprove;
    let working_dir = std::env::temp_dir().join("snap-monitor-wiring-auto-test");
    let _ = std::fs::create_dir_all(&working_dir);
    let background = snap_core::tools::background::BackgroundList::new();
    let context = snap_core::tools::ToolContext::new(
        working_dir.as_path(),
        working_dir.as_path(),
        &config,
        &approver,
        CancellationToken::new(),
        &background,
    );

    // 재요청 감싼기가 쓰는 것과 같은 손 묶음(프로덕션 턴 조립과 같은 조립).
    let limit = Arc::new(LimitExceededFlag::new());
    let break_flag: snap_core::monitor::BreakFlagHandle = Arc::new(BreakFlag::new());
    let events_seen: Arc<Mutex<u32>> = Arc::new(Mutex::new(0));
    let events = Arc::new(CountingSink {
        seen: Arc::clone(&events_seen),
    }) as Arc<dyn MonitorEventSink>;
    let strategy_calls: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
    let handler: CorrectionHandler = {
        let calls = Arc::clone(&strategy_calls);
        Arc::new(move |event: &CorrectionEvent| {
            calls
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(event.attempt);
            true
        })
    };

    // 프로덕션 루프와 같은 심기: 턴마다 한 번 상태를 만들어 컨텍스트에 담음.
    context.set_monitor_state(StepMonitorContext {
        break_flag: Arc::clone(&break_flag),
        limit: Arc::clone(&limit),
        events: Arc::clone(&events),
        handler: Arc::clone(&handler),
    });

    let mut record = MessageRecord::new();
    record.start("규범", None, "과제");
    let value = json!({"path": "a.txt"});
    let calls: Vec<RecordedToolCall> = (0..TOOL_REPEAT_MIN_COUNT)
        .map(|_| RecordedToolCall::new(None, FAKE_TOOL, &value.to_string()))
        .collect();
    record_tool_results(&mut record, &calls, &registry, &context, false).await;

    let seen = strategy_calls.lock().unwrap_or_else(|e| e.into_inner());
    assert!(
        !seen.is_empty(),
        "자동 모드: 도구 호출 감지가 교정 루프까지 이어지고 전략 적용 콜백이 불림"
    );
    assert!(
        break_flag.raised(),
        "자동 모드 감지가 재요청 감싼기가 읽는 끊기 표시를 씀(같은 손)"
    );
    assert_eq!(
        *events_seen.lock().unwrap_or_else(|e| e.into_inner()),
        1,
        "감지·교정 결과가 세션 로그 이벤트 창구(같은 손)에 남음"
    );
    assert!(
        !limit.raised(),
        "상한 안에서 성공하면 초과 표시가 없음(상한 한 곳 판정)"
    );
}

/// 자동 모드 설정 텍스트. 모드 detect-and-correct, 감시 켬.
fn auto_mode_config_text() -> &'static str {
    r#"{
  "monitor": {
    "enabled": true,
    "mode": "detect-and-correct",
    "correction_max_attempts": 3,
    "rules": {
      "language_mix": true,
      "language_drift": true,
      "repetition": true,
      "tool_repeat": true
    }
  }
}"#
}

/// 감시 꺼짐 설정 텍스트. 감시 켬 false, 모드는 자동 그대로.
fn monitor_off_config_text() -> &'static str {
    r#"{
  "monitor": {
    "enabled": false,
    "mode": "detect-and-correct",
    "correction_max_attempts": 3,
    "rules": {
      "language_mix": true,
      "language_drift": true,
      "repetition": true,
      "tool_repeat": true
    }
  }
}"#
}

/// 감시가 꺼져 있으면(`enabled: false`) 스텝 경로가 심은 손을 쓰지 않는지 확인.
/// 켬+모드 판정 정본(`monitoring_active`)을 스텝 경로도 같은 기준 씀(델타 경로와 통일).
#[tokio::test]
async fn disabled_monitor_keeps_step_hands_unused() {
    let mut registry = ToolRegistry::new();
    registry
        .register(Box::new(StepTool))
        .expect("test registers the step tool");
    let config: snap_core::config::Config = config_from_str(
        monitor_off_config_text(),
        std::path::Path::new("test-monitor-off.jsonc"),
    )
    .expect("test monitor-off config parses");
    let approver = NoApprove;
    let working_dir = std::env::temp_dir().join("snap-monitor-off-test");
    let _ = std::fs::create_dir_all(&working_dir);
    let background = snap_core::tools::background::BackgroundList::new();
    let context = snap_core::tools::ToolContext::new(
        working_dir.as_path(),
        working_dir.as_path(),
        &config,
        &approver,
        CancellationToken::new(),
        &background,
    );

    // 자동 모드 시험과 같은 손 묶음을 심되, 감시가 꺼져 있어 손이 쓰지면 안 됨.
    let limit = Arc::new(LimitExceededFlag::new());
    let break_flag: snap_core::monitor::BreakFlagHandle = Arc::new(BreakFlag::new());
    let events_seen: Arc<Mutex<u32>> = Arc::new(Mutex::new(0));
    let events = Arc::new(CountingSink {
        seen: Arc::clone(&events_seen),
    }) as Arc<dyn MonitorEventSink>;
    let strategy_calls: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
    let handler: CorrectionHandler = {
        let calls = Arc::clone(&strategy_calls);
        Arc::new(move |event: &CorrectionEvent| {
            calls
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(event.attempt);
            true
        })
    };
    context.set_monitor_state(StepMonitorContext {
        break_flag: Arc::clone(&break_flag),
        limit: Arc::clone(&limit),
        events: Arc::clone(&events),
        handler: Arc::clone(&handler),
    });

    let mut record = MessageRecord::new();
    record.start("규범", None, "과제");
    let value = json!({"path": "a.txt"});
    let calls: Vec<RecordedToolCall> = (0..TOOL_REPEAT_MIN_COUNT)
        .map(|_| RecordedToolCall::new(None, FAKE_TOOL, &value.to_string()))
        .collect();
    record_tool_results(&mut record, &calls, &registry, &context, false).await;

    let seen = strategy_calls.lock().unwrap_or_else(|e| e.into_inner());
    assert!(
        seen.is_empty(),
        "감시 꺼짐(enabled=false): 반복이 임계값까지 이어져도 교정 루프까지 가지 않음"
    );
    assert!(
        !break_flag.raised(),
        "감시 꺼짐: 끊기 표시가 세워지지 않음(재요청 감싼기가 건드리지 않음)"
    );
    assert_eq!(
        *events_seen.lock().unwrap_or_else(|e| e.into_inner()),
        0,
        "감시 꺼짐: 세션 로그 이벤트가 남지 않음"
    );
}

/// 자동 모드 설정을 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
fn auto_mode_config() -> snap_core::config::Config {
    config_from_str(
        auto_mode_config_text(),
        std::path::Path::new("test-auto.jsonc"),
    )
    .expect("test auto-mode config parses")
}
