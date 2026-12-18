//! 반복 지적 전략. 감지 원문 조각과 근거 값을 반복 지적 메시지에 넣어 다시 돌림.

use crate::agent::Role;
use crate::consts::monitor::CORRECTION_MEASURED_MAX_CHARS;
use crate::locale::monitor::CORRECTION_REPETITION_FEEDBACK;
use crate::locale::monitor::CORRECTION_REPETITION_MEASURED_PREFIX;

/// 반복 지적 메시지 하나. 역할과 본문을 담아 요청 메시지 목록에 그대로 넣음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CritiqueMessage {
    /// 메시지 역할. 반복 지적은 사용자 역할로 넣음.
    pub role: String,

    /// 감지 원문 조각·근거 값·교정 지시를 이어 붙인 본문.
    pub content: String,
}

/// 감지 결과를 받아 반복 지적 메시지를 만들어 돌려줌.
/// 원문 조각(`evidence`)이 1순위이고, 근거 값(`measured`)이 있으면 잘라 함께 싣음.
#[must_use]
pub fn critique_message(evidence: &str, measured: Option<&str>) -> CritiqueMessage {
    CritiqueMessage {
        role: Role::User.as_str().to_owned(),
        content: assemble(evidence, measured),
    }
}

/// 원문 조각·근거 값·교정 지시를 이어 붙인 본문. 빈 조각은 빼고 붙임.
fn assemble(evidence: &str, measured: Option<&str>) -> String {
    let mut parts = Vec::new();
    if !evidence.is_empty() {
        parts.push(evidence.to_owned());
    }
    if let Some(value) = measured.filter(|value| !value.is_empty()) {
        parts.push(measured_part(value));
    }
    parts.push(CORRECTION_REPETITION_FEEDBACK.to_owned());
    parts.join("\n")
}

/// 근거 값 문구. 상한을 넘으면 잘라서 싣음.
fn measured_part(value: &str) -> String {
    let clipped = value
        .chars()
        .take(CORRECTION_MEASURED_MAX_CHARS)
        .collect::<String>();
    format!("{CORRECTION_REPETITION_MEASURED_PREFIX}: {clipped}")
}
