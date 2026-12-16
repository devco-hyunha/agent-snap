//! 도구 호출 반복 감시체. 같은 도구·같은 인자 호출이 이어지는 상태를 보고 감지 결과를 돌려준다.

use serde_json::Value;

use crate::consts::monitor::TOOL_REPEAT_MIN_COUNT;
use crate::llm::ChunkDelta;
use crate::monitor::Monitor;
use crate::monitor::detect::Detection;
use crate::monitor::detect::DetectionCategory;
use crate::monitor::detect::DetectionHit;
use crate::monitor::detect::DetectionSignal;
use crate::monitor::monitor_rule::RULE_TOOL_CALL_REPEATED;
use crate::monitor::tool_repeat::normalize::normalize_call;
use crate::monitor::tool_repeat::types::NormalizedCall;

/// 도구 호출 반복 감시체. 연달아 같은 호출이 임계값에 도달하면 감지한다.
#[derive(Debug, Default)]
pub struct ToolRepeatMonitor {
    /// 직전 호출과 그 직전까지의 연쇄 횟수. 다른 호출이 들어오면 리셋됨.
    last_call: Option<NormalizedCall>,
    streak: usize,
    /// 이번 연쇄가 이어진 스텝 시작 번호. 다른 호출이 들어오면 새 연쇄로 다시 센다.
    streak_start_step: usize,
    /// 전체 스텝 수 세기. 다른 호출이 들어와도 늘림.
    step_seen: usize,
}

impl Monitor for ToolRepeatMonitor {
    /// 청크 감시는 글자 감시기들이 맡으므로 도구 호출 반복 감시기는 감지하지 않는다.
    fn on_chunk(&mut self, _chunk: &ChunkDelta) -> Detection {
        Detection::None
    }

    /// 스텝 감시. 정규화한 호출이 직전 호출과 같으면 연쇄를 세고, 임계값 도달 시 감지한다.
    fn on_step(&mut self, tool_name: &str, arguments: &Value) -> Detection {
        let call = normalize_call(tool_name, arguments);
        // 직전 호출과 다른 호출이 들어오면 연쇄가 끊긴 것으로 보고 새로 센다.
        if self.last_call.as_ref() != Some(&call) {
            self.last_call = Some(call);
            self.streak = 1;
            self.streak_start_step = self.step_seen;
            self.step_seen += 1;
            return Detection::None;
        }
        self.streak += 1;
        self.step_seen += 1;
        if self.streak < TOOL_REPEAT_MIN_COUNT {
            return Detection::None;
        }
        Detection::Found(Box::new(DetectionHit {
            category: DetectionCategory::ToolCallRepetition,
            signal: DetectionSignal::ToolCall {
                name: call.name.clone(),
                arguments: call.arguments.clone(),
                repeats: self.streak,
                streak_step: self.streak_start_step,
            },
            evidence: call.arguments.clone(),
            rule: RULE_TOOL_CALL_REPEATED.to_owned(),
            measured: None,
        }))
    }
}
