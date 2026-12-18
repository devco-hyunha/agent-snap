//! 교정 모듈. 교정 루프 흐름·모드 3종·오류·전략 4종·세션 로그 이벤트 기록을 선언한다.

mod error;
mod log;
mod log_types;
mod r#loop;
mod mode;
mod strategies;

pub use error::CorrectionError;
pub use log::EVENT_KIND_CORRECT;
pub use log::EVENT_KIND_DETECT;
pub use log::SessionEventLog;
pub use log::SessionLogError;
pub use log_types::CorrectionOutcome;
pub use log_types::SessionEventLine;
pub use log_types::category_key;
pub use log_types::mode_key;
pub use log_types::outcome_of;
pub use r#loop::CorrectionLoop;
pub use mode::CorrectionMode;
pub use strategies::ContinuationPlan;
pub use strategies::CorrectionTask;
pub use strategies::CritiqueMessage;
pub use strategies::FallbackStrategy;
pub use strategies::RegeneratePlan;
pub use strategies::SamplingAdjustment;
pub use strategies::adjust_sampling;
pub use strategies::apply_sampling;
pub use strategies::clean_prefix;
pub use strategies::continuation_plan;
pub use strategies::corrected_sampling;
pub use strategies::critique_message;
pub use strategies::regenerate_plan;
pub use strategies::repetition_penalty;
pub use strategies::strategy_without_continuation;
// 전략 적용 함수는 `CorrectionLoop::run`의 클로저 매개변수로만 받음.
