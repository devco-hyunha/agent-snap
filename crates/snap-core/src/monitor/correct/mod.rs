//! 교정 모듈. 교정 루프 흐름·모드 3종·오류·전략 4종·세션 로그 이벤트 기록 선언.
//! 세션 로그 기록은 `log/` 묶음(이벤트 한 줄 `log/types`, 쓰기 실패 `log/error`)이 맡음.

mod error;
mod log;
mod r#loop;
mod mode;
mod setting_names;
mod strategies;

pub use error::CorrectionError;
pub use log::CorrectionOutcome;
pub use log::EVENT_KIND_CORRECT;
pub use log::EVENT_KIND_DETECT;
pub use log::SessionEventLine;
pub use log::SessionEventLog;
pub use log::SessionLogError;
pub use log::category_key;
pub use log::mode_key;
pub use log::outcome_of;
pub use r#loop::CorrectionLoop;
pub use mode::CorrectionMode;
pub use setting_names::is_mode_name;
pub use setting_names::mode_of_setting;
pub use strategies::ContinuationPlan;
pub use strategies::CorrectionStrategy;
pub use strategies::CorrectionTask;
pub use strategies::CritiqueMessage;
pub use strategies::FallbackStrategy;
pub use strategies::RegeneratePlan;
pub use strategies::SamplingAdjustment;
pub use strategies::adjust_sampling;
pub use strategies::apply_sampling;
pub use strategies::category_strategy;
pub use strategies::clean_prefix;
pub use strategies::continuation_plan;
pub use strategies::corrected_sampling;
pub use strategies::critique_message;
pub use strategies::regenerate_plan;
pub use strategies::repetition_penalty;
pub use strategies::strategy_of_name;
pub use strategies::strategy_without_continuation;
// 전략 적용 함수는 `CorrectionLoop::run`의 클로저 매개변수로만 받음.
