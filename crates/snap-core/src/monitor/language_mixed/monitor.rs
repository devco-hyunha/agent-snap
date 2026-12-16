//! 언어 혼합 감시체. 델타 본문을 받아 감시 트레이트 계약을 이행한다.

use crate::llm::ChunkDelta;
use crate::llm::FieldText;
use crate::monitor::Monitor;
use crate::monitor::detect::Detection;
use crate::monitor::detect::DetectionCategory;
use crate::monitor::detect::DetectionHit;
use crate::monitor::detect::DetectionSignal;
use crate::monitor::evidence::line_at;
use crate::monitor::language_mixed::scan::scan_mixed_spans;
use crate::monitor::monitor_rule::RULE_LANGUAGE_MIX_FOREIGN_SCRIPT;

/// 언어 혼합 감시체. 대상 언어 문장 안의 한자·가나 구간을 감지한다.
#[derive(Debug, Default)]
pub struct LanguageMixedMonitor;

impl Monitor for LanguageMixedMonitor {
    /// 델타 본문에서 한자·가나 구간을 찾아 감지 결과를 돌려준다.
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection {
        let text = match &chunk.content {
            FieldText::Text(text) => text.as_str(),
            _ => return Detection::None,
        };
        let spans = scan_mixed_spans(text);
        let Some(span) = spans.first() else {
            return Detection::None;
        };
        Detection::Found(Box::new(DetectionHit {
            category: DetectionCategory::LanguageMix,
            signal: DetectionSignal::ForeignScript {
                start: span.start,
                end: span.end,
                text: span.text.clone(),
            },
            evidence: line_at(text, span.start),
            rule: RULE_LANGUAGE_MIX_FOREIGN_SCRIPT.to_owned(),
            measured: None,
        }))
    }

    /// 스텝 감시는 도구 호출 반복 감시기가 맡으므로 언어 혼합 감시기는 감지하지 않는다.
    fn on_step(&mut self, _tool_name: &str, _arguments: &serde_json::Value) -> Detection {
        Detection::None
    }
}
