//! 턴·세션 토큰 비용 계산 및 `max_cost` 예산 상한 판정.

use crate::config::types::ModelConfig;
use crate::session::cost_types::ModelPricing;
use crate::session::cost_types::SessionCostSummary;
use crate::session::record::StoredTurn;

/// 100만 토큰 단위 제수.
const ONE_MILLION: f64 = 1_000_000.0;

/// `ModelConfig`에서 선택 단가 묶음 추출.
#[must_use]
pub const fn pricing_of(model: &ModelConfig) -> ModelPricing {
    ModelPricing {
        input_cost_per_1m: model.input_cost_per_1m,
        output_cost_per_1m: model.output_cost_per_1m,
        cached_input_cost_per_1m: model.cached_input_cost_per_1m,
    }
}

/// 단일 턴 토큰 사용량과 선택 단가로 추정 비용 계산(단가 미설정 시 `0.0`).
#[must_use]
pub fn compute_turn_cost(
    prompt_tokens: u64,
    completion_tokens: u64,
    cached_tokens: u64,
    pricing: ModelPricing,
) -> f64 {
    if !pricing.has_pricing() {
        return 0.0;
    }
    let uncached_prompt = prompt_tokens.saturating_sub(cached_tokens) as f64;
    let cached = cached_tokens.min(prompt_tokens) as f64;
    let completion = completion_tokens as f64;
    let in_rate = pricing.input_cost_per_1m.unwrap_or(0.0);
    let out_rate = pricing.output_cost_per_1m.unwrap_or(0.0);
    let cache_rate = pricing.cached_input_cost_per_1m.unwrap_or(in_rate);
    (uncached_prompt * in_rate + cached * cache_rate + completion * out_rate) / ONE_MILLION
}

/// 저장된 세션 턴 목록의 누적 토큰·비용·예산 초과 여부 집계.
#[must_use]
pub fn summarize_session_cost(
    turns: &[StoredTurn],
    pricing: ModelPricing,
    max_cost: Option<f64>,
) -> SessionCostSummary {
    let prompt_tokens: u64 = turns.iter().map(|t| t.prompt_tokens).sum();
    let completion_tokens: u64 = turns.iter().map(|t| t.completion_tokens).sum();
    let cached_tokens: u64 = turns.iter().map(|t| t.cached_tokens).sum();
    let estimated_cost =
        compute_turn_cost(prompt_tokens, completion_tokens, cached_tokens, pricing);
    let over_budget = is_over_budget(estimated_cost, pricing, max_cost);
    SessionCostSummary {
        prompt_tokens,
        completion_tokens,
        cached_tokens,
        estimated_cost,
        max_cost,
        over_budget,
    }
}

/// 누적 비용이 예산 상한(`max_cost`)을 넘겼는지 판별(단가 미설정 로컬 모델은 항상 거짓).
#[must_use]
pub fn is_over_budget(estimated_cost: f64, pricing: ModelPricing, max_cost: Option<f64>) -> bool {
    if !pricing.has_pricing() {
        return false;
    }
    max_cost.is_some_and(|cap| estimated_cost >= cap)
}
