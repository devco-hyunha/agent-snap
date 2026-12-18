//! 샘플링 조정 전략. 감지 범주로 온도·반복 벌점 조정 값을 정함.
//! 온도 방향은 범주마다 반대라(언어=낮추기, 추론 반복=올리기) 범주별 분기만 쓴다.
//! 온도 범위는 설정 검증(`consts/limits.rs`)과 같은 상수로 자른다.

use crate::config::Sampling;
use crate::consts::limits::TEMPERATURE_MAX;
use crate::consts::limits::TEMPERATURE_MIN;
use crate::consts::monitor::SAMPLING_LANGUAGE_REPETITION_PENALTY;
use crate::consts::monitor::SAMPLING_LANGUAGE_TEMPERATURE_FACTOR;
use crate::consts::monitor::SAMPLING_REASONING_REPETITION_PENALTY;
use crate::consts::monitor::SAMPLING_REASONING_TEMPERATURE_BONUS;
use crate::monitor::correct::strategies::types::SamplingAdjustment;
use crate::monitor::detect::DetectionCategory;

/// 감지 범주에 맞는 온도·반복 벌점 조정 값을 돌려줌. 범주 밖(기타·도구 반복)은 없음.
#[must_use]
pub const fn adjust_sampling(category: DetectionCategory) -> Option<SamplingAdjustment> {
    match category {
        DetectionCategory::LanguageMix | DetectionCategory::LanguageDrift => {
            Some(lower_temperature())
        }
        DetectionCategory::CharRepetition => Some(raise_temperature()),
        DetectionCategory::ToolCallRepetition | DetectionCategory::Other => None,
    }
}

/// 원래 온도에 조정 값을 적용한 온도. 조정 값이 없으면 원래 온도를 그대로 돌려줌.
#[must_use]
pub fn apply_sampling(category: DetectionCategory, temperature: f64) -> f64 {
    let Some(adjustment) = adjust_sampling(category) else {
        return temperature;
    };
    let scaled = temperature * adjustment.temperature_factor + adjustment.temperature_bonus;
    scaled.clamp(TEMPERATURE_MIN, TEMPERATURE_MAX)
}

/// 요청 샘플링을 교정 값으로 바꿈. 온도 칸이 없으면 온도를 조정하지 않음.
/// 범주에 조정 값이 없으면 원래 샘플링을 그대로 돌려줌.
#[must_use]
pub fn corrected_sampling(category: DetectionCategory, sampling: &Sampling) -> Sampling {
    match adjust_sampling(category) {
        Some(_) => Sampling {
            temperature: sampling
                .temperature
                .map(|temperature| apply_sampling(category, temperature)),
            top_p: sampling.top_p,
            max_tokens: sampling.max_tokens,
        },
        None => *sampling,
    }
}

/// 원래 온도에 반복 벌점을 더한 값. 0에 가까울수록 같은 문구를 적게 씀.
#[must_use]
pub fn repetition_penalty(category: DetectionCategory, current: f64) -> f64 {
    match adjust_sampling(category) {
        Some(adjustment) => current + adjustment.repetition_penalty,
        None => current,
    }
}

/// 언어 감시 조정. 온도를 낮추고 같은 문구 반복을 누름.
const fn lower_temperature() -> SamplingAdjustment {
    SamplingAdjustment {
        temperature_factor: SAMPLING_LANGUAGE_TEMPERATURE_FACTOR,
        temperature_bonus: 0.0,
        repetition_penalty: SAMPLING_LANGUAGE_REPETITION_PENALTY,
    }
}

/// 추론 반복 조정. 온도를 올리고 같은 문구 반복을 더 강하게 누름.
const fn raise_temperature() -> SamplingAdjustment {
    SamplingAdjustment {
        temperature_factor: 1.0,
        temperature_bonus: SAMPLING_REASONING_TEMPERATURE_BONUS,
        repetition_penalty: SAMPLING_REASONING_REPETITION_PENALTY,
    }
}
