//! 감시 트레이트 형태 확인. 구현체가 청크·스텝을 모두 받고, 결과 타입으로
//! 제외 판정(코드 위치 신호)을 표현할 수 있는지 확인.

use serde_json::json;
use snap_core::llm::ChunkDelta;
use snap_core::llm::FieldText;
use snap_core::monitor::Detection;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::DetectionHit;
use snap_core::monitor::DetectionSignal;
use snap_core::monitor::Monitor;
use snap_core::monitor::RULE_TOOL_CALL_REPEATED;

/// 시나리오대로 감지 결과를 돌려주는 트레이트 구현.
struct ScriptedMonitor {
    /// 청크 감시에 돌려줄 값 목록.
    chunk_detections: Vec<Detection>,

    /// 이번 감시가 처리한 청크 수.
    seen_chunks: usize,
}

impl Monitor for ScriptedMonitor {
    /// 목록 순서대로 감지 결과를 돌려줌. 없으면 감지 없음.
    fn on_chunk(&mut self, _chunk: &ChunkDelta) -> Detection {
        let index = self.seen_chunks;
        self.seen_chunks += 1;
        self.chunk_detections
            .get(index)
            .cloned()
            .unwrap_or(Detection::None)
    }

    /// 도구 호출 이름과 인자를 신호에 담아 감지 결과를 돌려줌.
    fn on_step(&mut self, tool_name: &str, arguments: &serde_json::Value) -> Detection {
        let signal = DetectionSignal::ToolCall {
            name: tool_name.to_string(),
            arguments: arguments.to_string(),
            repeats: 3,
            streak_step: 0,
        };
        Detection::Found(Box::new(DetectionHit {
            category: DetectionCategory::ToolCallRepetition,
            signal,
            evidence: arguments.to_string(),
            rule: RULE_TOOL_CALL_REPEATED.to_owned(),
            measured: None,
        }))
    }
}

/// 코드 위치 신호로 "여기만 제외" 판정을 표현할 수 있음(05-2 연동 전제).
#[test]
fn exclusion_is_representable_as_detection_result() {
    let mut monitor = ScriptedMonitor {
        chunk_detections: vec![
            // 코드 블록 안이라 감지 없음.
            Detection::None,
            // 인라인 코드 구간(문자 2~7)은 신호에 범위로 담김.
            Detection::Found(Box::new(DetectionHit {
                category: DetectionCategory::Other,
                signal: DetectionSignal::ForeignScript {
                    start: 2,
                    end: 7,
                    text: "abcde".to_string(),
                },
                evidence: "bcde".to_string(),
                rule: "test_scripted".to_owned(),
                measured: None,
            })),
        ],
        seen_chunks: 0,
    };

    let first = monitor.on_chunk(&sample_chunk());
    let second = monitor.on_chunk(&sample_chunk());

    assert_eq!(first, Detection::None, "첫 청크는 감지 없음");
    match second {
        Detection::Found(hit) => match hit.signal {
            DetectionSignal::ForeignScript { start, end, .. } => {
                assert_eq!((start, end), (2, 7), "구간 신호는 범위를 담음");
            }
            other => panic!("unexpected signal: {other:?}"),
        },
        other => panic!("expected detection, got {other:?}"),
    }
}

/// 스텝 감시가 도구 호출 이름과 인자를 그대로 신호에 담음.
#[test]
fn step_detection_carries_tool_name_and_arguments() {
    let mut monitor = ScriptedMonitor {
        chunk_detections: Vec::new(),
        seen_chunks: 0,
    };

    let detected = monitor.on_step("read_file", &json!({"path": "a.txt"}));

    match detected {
        Detection::Found(hit) => match hit.signal {
            DetectionSignal::ToolCall {
                name,
                arguments,
                repeats,
                ..
            } => {
                assert_eq!(name, "read_file");
                assert_eq!(repeats, 3);
                let parsed: serde_json::Value =
                    serde_json::from_str(&arguments).expect("test parses arguments json");
                assert_eq!(parsed, json!({"path": "a.txt"}));
            }
            other => panic!("unexpected signal: {other:?}"),
        },
        other => panic!("expected detection, got {other:?}"),
    }
}

/// 트레이트 객체로 쓸 수 있음(규칙·판정 모델 구현체가 태어남).
#[test]
fn monitor_is_object_safe_for_future_implementations() {
    let mut monitor: Box<dyn Monitor> = Box::new(ScriptedMonitor {
        chunk_detections: vec![Detection::None],
        seen_chunks: 0,
    });
    assert_eq!(monitor.on_chunk(&sample_chunk()), Detection::None);
}

/// 문자열 본문만 든 델타 조각 하나.
fn sample_chunk() -> ChunkDelta {
    ChunkDelta {
        content: FieldText::Text("가나다".to_string()),
        reasoning: Vec::new(),
        tool_calls: Vec::new(),
        unknown_fields: Default::default(),
        usage: None,
        finish_reason: None,
    }
}
