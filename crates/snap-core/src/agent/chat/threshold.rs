//! 미리 압축 판정(결정 79). 창을 넘기 전에 더 이른 기준(퍼센트·토큰 OR)에서 압축 시작을 정함.
//! 토큰 추정은 `session::estimate_prompt_tokens` 재사용, 파이프라인 로직은 04-2 정본.
//! 임계 재료 계산(창 한도·설정 임계치)도 이 판정 재료라 한 파일에 둔다.

use crate::agent::chat::threshold_types::CompactThreshold;
use crate::agent::chat::threshold_types::ThresholdVerdict;
use crate::agent::types::RecordedMessage;
use crate::config::types::Config;
use crate::consts::defaults::DEFAULT_CONTEXT_WINDOW;
use crate::session::estimate_prompt_tokens;

/// 대화가 임계치에 도달했는지 판정. 퍼센트 기준과 토큰 기준 중 더 이른 값(OR)을 넘으면 참.
#[must_use]
pub fn threshold_reached(
    messages: &[RecordedMessage],
    context_window: u64,
    threshold: &CompactThreshold,
) -> ThresholdVerdict {
    let texts: Vec<&str> = messages
        .iter()
        .map(|message| message.content.as_str())
        .collect();
    let tokens = estimate_prompt_tokens(&texts);
    let effective_limit = effective_limit_of(context_window, threshold);
    ThresholdVerdict {
        needed: tokens >= effective_limit,
        tokens,
        effective_limit,
    }
}

/// 지금 적용된 압축 기준 토큰 수. 퍼센트 기준과 토큰 기준 중 더 이른(작은) 값(결정 79 OR).
#[must_use]
pub fn effective_limit_of(context_window: u64, threshold: &CompactThreshold) -> u64 {
    window_percent_limit(context_window, threshold.percent)
        .min(threshold.tokens)
        .max(1)
}

/// 창 대비 퍼센트 기준 토큰 수. 사용률이 퍼센트에 닿으면 그 자리.
#[must_use]
pub fn window_percent_limit(context_window: u64, percent: u64) -> u64 {
    // 오버플로를 줄이려고 나누기 대신 먼저 곱함.
    let limit = context_window * percent / 100;
    // 0이 되지 않게 최소 1.
    limit.max(1)
}

/// 지금 쓸 창 한도. 설정에 모델 창이 있으면 그 값, 없으면 기본값(결정 20).
#[must_use]
pub fn config_window(config: &Config) -> u64 {
    config
        .endpoints
        .iter()
        .flat_map(|endpoint| endpoint.models.iter())
        .map(|model| model.context_window)
        .max()
        .unwrap_or(DEFAULT_CONTEXT_WINDOW)
}

/// 설정의 압축 임계치(결정 79). 퍼센트·토큰 두 값 그대로 판정에 넘김.
#[must_use]
pub fn threshold_of(config: &Config) -> CompactThreshold {
    CompactThreshold {
        percent: config.context.compact_percent,
        tokens: config.context.compact_tokens,
    }
}

/// 지금 대화가 미리 압축 대상인지(결정 79: 퍼센트·토큰 중 더 이른 값).
#[must_use]
pub fn compact_due(messages: &[RecordedMessage], config: &Config) -> ThresholdVerdict {
    threshold_reached(messages, config_window(config), &threshold_of(config))
}
