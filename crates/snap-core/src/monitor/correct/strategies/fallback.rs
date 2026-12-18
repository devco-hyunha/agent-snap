//! 폴백 고르기. 이어 쓰기에서 서버 미지원을 받으면 넘길 전략을 정함.
//! 이어 쓰기·재생성·샘플링 조정은 감지 범주에서 정해지고, 폴백으로 넘기는 값만 정함.

use crate::monitor::detect::DetectionCategory;

/// 이어 쓰기를 못 쓸 때 넘길 다음 전략. 전략 본문이 아니라 넘길 순서만 담음.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallbackStrategy {
    /// 샘플링 조정(언어 감시). 온도 낮추기로 다시 돌림.
    Sampling,

    /// 재생성(그 밖). 교정 지시를 붙여 다시 생성함.
    Regenerate,
}

/// 이어 쓰기 실패 뒤 넘길 전략을 정함.
/// 언어 감시는 샘플링 조정, 그 밖 범주는 재생성을 먼저 넘김(반복 지적은 상한 안에서 함께 돌는 다른 전략).
#[must_use]
pub const fn strategy_without_continuation(category: DetectionCategory) -> FallbackStrategy {
    match category {
        DetectionCategory::LanguageMix | DetectionCategory::LanguageDrift => {
            FallbackStrategy::Sampling
        }
        DetectionCategory::CharRepetition
        | DetectionCategory::ToolCallRepetition
        | DetectionCategory::Other => FallbackStrategy::Regenerate,
    }
}
