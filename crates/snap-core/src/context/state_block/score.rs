//! `<snap_state>` 점수·감쇠·반복 보너스 계산.

use crate::consts::context::DECAY_FLOOR;
use crate::consts::context::DECAY_HALF_LIFE_TURNS;
use crate::consts::context::DECAY_SPAN;
use crate::consts::context::SCORE_DIVISOR;
use crate::consts::context::WEIGHT_DECISION;
use crate::consts::context::WEIGHT_EDIT;
use crate::consts::context::WEIGHT_INDEX;
use crate::consts::context::WEIGHT_PROMPT;
use crate::consts::context::WEIGHT_TOOL_ERROR;
use crate::context::journal::JournalKind;

/// 이벤트 종류별 기본 가중치 반환.
#[must_use]
pub const fn kind_weight(kind: JournalKind) -> f64 {
    match kind {
        JournalKind::ToolError => WEIGHT_TOOL_ERROR,
        JournalKind::Decision => WEIGHT_DECISION,
        JournalKind::Prompt => WEIGHT_PROMPT,
        JournalKind::Edit => WEIGHT_EDIT,
        JournalKind::Index => WEIGHT_INDEX,
    }
}

/// 반감기 4턴·하한 0.25 감쇠 계수 계산.
#[must_use]
pub fn decay_factor(age_turns: u32) -> f64 {
    DECAY_FLOOR + DECAY_SPAN * 2.0_f64.powf(-(age_turns as f64) / DECAY_HALF_LIFE_TURNS)
}

/// 반복 횟수 기반 보너스 배수 계산(`1 + floor(log2(repeat))`).
#[must_use]
pub fn repeat_bonus(repeat: u32) -> u32 {
    let clamped = repeat.max(1);
    1 + (clamped as f64).log2().floor() as u32
}

/// 저널 이벤트 최종 우선순위 점수 계산.
#[must_use]
pub fn compute_score(kind: JournalKind, age_turns: u32, repeat: u32) -> f64 {
    kind_weight(kind) * decay_factor(age_turns) / SCORE_DIVISOR * f64::from(repeat_bonus(repeat))
}
