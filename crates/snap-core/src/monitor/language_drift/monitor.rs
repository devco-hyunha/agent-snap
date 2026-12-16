//! 언어 이탈 감시체. 델타 본문의 비율을 잴 임계값을 넘으면 감지 결과를 돌려준다.

use crate::consts::monitor::LANGUAGE_DRIFT_MIN_WORDS;
use crate::consts::monitor::LANGUAGE_DRIFT_THRESHOLD_PERCENT;
use crate::llm::ChunkDelta;
use crate::llm::FieldText;
use crate::monitor::Monitor;
use crate::monitor::detect::Detection;
use crate::monitor::detect::DetectionCategory;
use crate::monitor::detect::DetectionHit;
use crate::monitor::detect::DetectionSignal;
use crate::monitor::evidence::excerpt;
use crate::monitor::language_drift::scan::scan_ratio;
use crate::monitor::language_drift::scripts::is_measured;
use crate::monitor::language_drift::scripts::is_target_script;
use crate::monitor::monitor_rule::RULE_LANGUAGE_DRIFT_RATIO;

/// 언어 이탈 감시체. 서술 문장의 문자 체계 비율로 이탈을 감지한다.
#[derive(Debug, Default)]
pub struct LanguageDriftMonitor;

impl Monitor for LanguageDriftMonitor {
    /// 델타 본문의 비율을 재고, 기준 문자 수와 이탈 비중이 임계값을 넘으면 감지한다.
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection {
        let text = match &chunk.content {
            FieldText::Text(text) => text.as_str(),
            _ => return Detection::None,
        };
        let ratio = scan_ratio(text);
        if !exceeds_threshold(ratio.measured, ratio.outside) {
            return Detection::None;
        }
        // 원문 조각은 이탈 문자가 처음 든 문장 구간을 스캔과 같은 보정으로 찾아 그 원문을 싣는다.
        let evidence = first_offending_span(text)
            .map(|(start, end)| excerpt(text, start, end))
            .unwrap_or_default();
        Detection::Found(Box::new(DetectionHit {
            category: DetectionCategory::LanguageDrift,
            signal: DetectionSignal::ScriptRatio {
                measured: ratio.measured,
                outside: ratio.outside,
            },
            evidence,
            rule: RULE_LANGUAGE_DRIFT_RATIO.to_owned(),
            measured: Some(format!("{}/{}", ratio.outside, ratio.measured)),
        }))
    }

    /// 스텝 감시는 도구 호출 반복 감시기가 맡으므로 언어 이탈 감시기는 감지하지 않는다.
    fn on_step(&mut self, _tool_name: &str, _arguments: &serde_json::Value) -> Detection {
        Detection::None
    }
}

/// 이탈 비중이 임계값을 넘는지 확인. 기준 문자가 0이면 비율 없이 감지하지 않는다.
fn exceeds_threshold(measured: usize, outside: usize) -> bool {
    if measured == 0 {
        return false;
    }
    outside * 100 > measured * LANGUAGE_DRIFT_THRESHOLD_PERCENT
}

/// 이탈 문자가 기준 문자 중 하나 이상 든 첫 줄. (시작, 끝)은 원문 문자 위치.
/// 스캔과 같은 보정(짧은 줄 제외·대문자 제외)을 그대로 따라 판정 근거 줄을 찾는다.
/// 시작·끝은 줄 본문(앞 공백·줄개행 제외) 경계라 줄 원문만 싣는다.
fn first_offending_span(text: &str) -> Option<(usize, usize)> {
    let mut char_pos = 0usize;
    for line in text.split_inclusive('\n') {
        let line_len = line.chars().count();
        let trimmed = line.trim_end_matches(['\n', '\r']);
        let body_len = trimmed.chars().count();
        if body_len != 0 && line_exceeds(line) {
            let before = line.chars().take(line_len - body_len).count();
            let leading = trimmed.chars().take_while(|ch| ch.is_whitespace()).count();
            let start = char_pos + before + leading;
            let end = char_pos + before + trimmed.chars().count();
            return Some((start, end));
        }
        char_pos += line_len;
    }
    None
}

/// 한 줄만 두고 임계값을 넘는지 확인. 비율 계산은 스캔과 같은 표를 쓴다.
fn line_exceeds(line: &str) -> bool {
    // 짧은 줄 제외 기준은 스캔(`scan.rs`)과 같은 상수를 쓴다.
    if line.split_whitespace().count() <= LANGUAGE_DRIFT_MIN_WORDS {
        return false;
    }
    let mut measured = 0usize;
    let mut outside = 0usize;
    for ch in line.chars().filter(|ch| is_measured(*ch)) {
        measured += 1;
        if !is_target_script(ch) {
            outside += 1;
        }
    }
    measured != 0 && outside * 100 > measured * LANGUAGE_DRIFT_THRESHOLD_PERCENT
}
