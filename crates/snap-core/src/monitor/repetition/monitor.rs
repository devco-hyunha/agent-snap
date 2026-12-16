//! 글자 반복 감시체. 델타 본문의 반복 후보를 잴 임계값을 넘으면 감지 결과를 돌려준다.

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
use crate::monitor::repetition::punct_scan::scan_punctuation_repeats;

/// 글자 반복 감시체. 접미·구분자·구조적 반복을 자체 감지로 본다.
#[derive(Debug, Default)]
pub struct RepetitionMonitor;

impl Monitor for RepetitionMonitor {
    /// 델타 본문의 반복 후보를 찾고, 임계값을 넘는 첫 후보를 감지로 돌려준다.
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection {
        let text = match &chunk.content {
            FieldText::Text(text) => text.as_str(),
            _ => return Detection::None,
        };
        let mut candidates = scan_char_repeats(text);
        candidates.extend(scan_punctuation_repeats(text));
        let Some(candidate) = candidates
            .into_iter()
            // 문자는 이어진 글자 수, 구분자 묶음은 이어진 횟수로 각각 판정한다.
            .find(|candidate| candidate.length >= REPETITION_MIN_COUNT)
        else {
            return Detection::None;
        };
        Detection::Found(Box::new(DetectionHit {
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
        }))
    }

    /// 스텝 감시는 도구 호출 반복 감시기가 맡으므로 글자 반복 감시기는 감지하지 않는다.
    fn on_step(&mut self, _tool_name: &str, _arguments: &serde_json::Value) -> Detection {
        Detection::None
    }
}
