//! 교정 전략 4종 모듈. 이어 쓰기·재생성·샘플링 조정·반복 지적과 데이터 타입을 파일로 나눔.

mod category_choice;
mod continuation;
mod fallback;
mod regenerate;
mod repetition_critique;
mod sampling;
mod types;

pub use category_choice::category_strategy;
pub use category_choice::strategy_of_name;
pub use continuation::clean_prefix;
pub use continuation::continuation_plan;
pub use fallback::FallbackStrategy;
pub use fallback::strategy_without_continuation;
pub use regenerate::regenerate_plan;
pub use repetition_critique::CritiqueMessage;
pub use repetition_critique::critique_message;
pub use sampling::adjust_sampling;
pub use sampling::apply_sampling;
pub use sampling::corrected_sampling;
pub use sampling::repetition_penalty;
pub use types::ContinuationPlan;
pub use types::CorrectionStrategy;
pub use types::CorrectionTask;
pub use types::RegeneratePlan;
pub use types::SamplingAdjustment;
