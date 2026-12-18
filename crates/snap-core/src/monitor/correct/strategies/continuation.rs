//! 이어 쓰기 전략. 감지 자리까지 잘라 교정 지시를 붙이고, 서버 미지원을 감지해 다른 전략으로 넘김.

use crate::consts::monitor::CONTINUATION_SENTENCE_ENDS;
use crate::locale::monitor::CORRECTION_INSTRUCTION_CONTINUATION;
use crate::monitor::correct::strategies::types::ContinuationPlan;
use crate::monitor::detect::DetectionSignal;

/// 잘린 본문과 붙일 교정 지시를 만들어 돌려줌.
/// 원문(`evidence`)이 1순위 입력이고, `signal`의 표식은 조각 안에서만 찾아 씀.
#[must_use]
pub fn continuation_plan(
    evidence: &str,
    signal: &DetectionSignal,
    server_supports_prefix: bool,
) -> ContinuationPlan {
    if !server_supports_prefix {
        return unsupported_plan();
    }
    let prefix = clean_prefix(evidence, signal);
    ContinuationPlan {
        prefix,
        instruction: CORRECTION_INSTRUCTION_CONTINUATION.to_owned(),
        unsupported: false,
    }
}

/// 서버 미지원 결과. 빈 본문과 미지원 표시만 담고 본문은 붙이지 않음.
fn unsupported_plan() -> ContinuationPlan {
    ContinuationPlan {
        prefix: String::new(),
        instruction: String::new(),
        unsupported: true,
    }
}

/// 원문에서 깨끗한 지점까지의 본문. 원문이 없으면 빈 값.
/// 신호가 가리킨 문제 구간 시작 앞 문장 끝까지를 남김. 문장 끝을 못 찾으면 빈 값(자르지 않음).
/// 문제 구간은 원문 조각(`evidence`) 안 문자 탐색으로 찾고, 전체 스트림 좌표는 쓰지 않음.
#[must_use]
pub fn clean_prefix(evidence: &str, signal: &DetectionSignal) -> String {
    if evidence.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = evidence.chars().collect();
    let Some(start) = problem_start(&chars, signal) else {
        return String::new();
    };
    let cut = chars[..start]
        .iter()
        .rposition(|ch| CONTINUATION_SENTENCE_ENDS.contains(ch))
        .map_or(0, |index| index + 1);
    chars[..cut].iter().collect()
}

/// 신호가 가리킨 문제 구간 시작 위치. 원문 조각(`evidence`) 안 문자 위치.
/// 신호에 든 표식을 조각 안에서 찾으며 못 찾으면 없음(좌표는 전체 스트림 기준이라 조각에 못 씀).
fn problem_start(chars: &[char], signal: &DetectionSignal) -> Option<usize> {
    match signal {
        DetectionSignal::ForeignScript { text, .. } => find_in_evidence(chars, text),
        DetectionSignal::RepeatedSpan { unit: text, .. } => find_repeat_start(chars, text),
        _ => None,
    }
}

/// 표식 문자를 원문 조각 안에서 찾아 첫 등장 위치를 돌려줌. 못 찾으면 없음.
fn find_in_evidence(chars: &[char], marker: &str) -> Option<usize> {
    let marker: Vec<char> = marker.chars().collect();
    if marker.is_empty() {
        return Some(chars.len());
    }
    chars
        .windows(marker.len())
        .position(|window| window == marker.as_slice())
}

/// 반복 단위 글자가 이어진 자리를 원문 조각 안에서 찾아 시작 위치를 돌려줌. 못 찾으면 없음.
/// 반복 감시체는 정규화(소문자)로 재므로 여기에서도 대소문자 없이 비교한다.
fn find_repeat_start(chars: &[char], unit: &str) -> Option<usize> {
    let unit: Vec<char> = unit
        .chars()
        .map(|ch| ch.to_lowercase().next().unwrap_or(ch))
        .collect();
    if unit.is_empty() {
        return Some(chars.len());
    }
    let glyphs: Vec<char> = chars
        .iter()
        .map(|ch| ch.to_lowercase().next().unwrap_or(*ch))
        .collect();
    glyphs
        .windows(unit.len())
        .position(|window| window == unit.as_slice())
}
