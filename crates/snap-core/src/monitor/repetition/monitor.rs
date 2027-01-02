//! 글자 반복 감시체. 델타 본문의 반복·CUSUM 누적 반복·추론 예산 초과를 감지.

use crate::consts::monitor::REPETITION_MIN_COUNT;
use crate::llm::ChunkDelta;
use crate::llm::FieldText;
use crate::monitor::Monitor;
use crate::monitor::detect::Detection;
use crate::monitor::detect::DetectionCategory;
use crate::monitor::detect::DetectionHit;
use crate::monitor::detect::DetectionSignal;
use crate::monitor::evidence::line_at;
use crate::monitor::monitor_rule::RULE_REPEATED_SPAN;
use crate::monitor::repetition::char_scan::scan_char_repeats;
use crate::monitor::repetition::cusum::CusumRepetitionDetector;
use crate::monitor::repetition::cusum::ReasoningBudgetGuard;
use crate::monitor::repetition::punct_scan::scan_punctuation_repeats;

/// 기본 추론 문자 예산 상한(사고 폭주 방지).
const DEFAULT_REASONING_BUDGET_CHARS: usize = 32_768;

/// 글자 반복 감시체. 접미·구분자·CUSUM 누적 반복·추론 예산 초과를 함께 감지.
#[derive(Debug)]
pub struct RepetitionMonitor {
    cusum: CusumRepetitionDetector,
    reasoning_budget: ReasoningBudgetGuard,
}

impl Default for RepetitionMonitor {
    fn default() -> Self {
        Self {
            cusum: CusumRepetitionDetector::new(0.25, 1.5),
            reasoning_budget: ReasoningBudgetGuard::new(DEFAULT_REASONING_BUDGET_CHARS),
        }
    }
}

impl Monitor for RepetitionMonitor {
    /// 델타 본문의 반복 후보·CUSUM 누적 반복·추론 예산 초과를 감지로 반환.
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection {
        for field in &chunk.reasoning {
            if let FieldText::Text(ref thought) = *field
                && self.reasoning_budget.record(thought)
            {
                return Detection::Found(Box::new(DetectionHit {
                    category: DetectionCategory::CharRepetition,
                    signal: DetectionSignal::Free("reasoning_budget_exceeded".to_owned()),
                    evidence: thought.chars().take(120).collect(),
                    rule: RULE_REPEATED_SPAN.to_owned(),
                    measured: Some(DEFAULT_REASONING_BUDGET_CHARS.to_string()),
                }));
            }
        }
        let text = match &chunk.content {
            FieldText::Text(text) => text.as_str(),
            _ => return Detection::None,
        };
        let mut candidates = scan_char_repeats(text);
        candidates.extend(scan_punctuation_repeats(text));
        if let Some(candidate) = candidates
            .into_iter()
            .find(|candidate| candidate.length >= REPETITION_MIN_COUNT)
        {
            return Detection::Found(Box::new(DetectionHit {
                category: DetectionCategory::CharRepetition,
                signal: DetectionSignal::RepeatedSpan {
                    start: candidate.start,
                    end: candidate.end,
                    unit: candidate.unit,
                    count: candidate.count,
                },
                evidence: line_at(text, candidate.start),
                rule: RULE_REPEATED_SPAN.to_owned(),
                measured: None,
            }));
        }
        // 약한 반복이 여러 청크에 걸쳐 누적되면 CUSUM 감지기로 포착.
        let weak_score = if text.len() >= 12 && text.chars().all(|c| !c.is_whitespace()) {
            0.35
        } else {
            0.0
        };
        if self.cusum.push_score(weak_score) {
            return Detection::Found(Box::new(DetectionHit {
                category: DetectionCategory::CharRepetition,
                signal: DetectionSignal::Free("cusum_repetition".to_owned()),
                evidence: text.chars().take(120).collect(),
                rule: RULE_REPEATED_SPAN.to_owned(),
                measured: None,
            }));
        }
        Detection::None
    }

    fn on_step(&mut self, _tool_name: &str, _arguments: &serde_json::Value) -> Detection {
        Detection::None
    }
}
