//! 모델 토큰 단가 및 세션 비용·예산 요약 타입 정의.

use serde::Serialize;

/// 모델별 100만 토큰당 선택 단가 묶음.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ModelPricing {
    /// 일반 입력 토큰 100만 개당 비용.
    pub input_cost_per_1m: Option<f64>,

    /// 출력 토큰 100만 개당 비용.
    pub output_cost_per_1m: Option<f64>,

    /// 캐시 적중 입력 토큰 100만 개당 비용.
    pub cached_input_cost_per_1m: Option<f64>,
}

impl ModelPricing {
    /// 단가가 하나라도 설정됐는지 판별(미설정 로컬 모델 구분용).
    #[must_use]
    pub const fn has_pricing(self) -> bool {
        self.input_cost_per_1m.is_some()
            || self.output_cost_per_1m.is_some()
            || self.cached_input_cost_per_1m.is_some()
    }
}

/// 세션 누적 토큰·추정 비용·예산 상한 요약.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SessionCostSummary {
    /// 누적 입력 토큰 수.
    pub prompt_tokens: u64,

    /// 누적 출력 토큰 수.
    pub completion_tokens: u64,

    /// 누적 캐시 적중 토큰 수.
    pub cached_tokens: u64,

    /// 누적 추정 비용(단가 미설정 시 `0.0`).
    pub estimated_cost: f64,

    /// 설정된 예산 상한(선택).
    pub max_cost: Option<f64>,

    /// 예산 초과 여부(단가 미설정 로컬 모델은 항상 거짓).
    pub over_budget: bool,
}
