//! 감시 모듈. 감시 트레이트·감지 결과 타입·감시 태스크 배선을 선언한다.

mod detect;
mod evidence;
mod language_drift;
mod language_mixed;
mod monitor_rule;
mod repetition;
mod task;
mod tool_repeat;
mod r#trait;

pub use detect::Detection;
pub use detect::DetectionCategory;
pub use detect::DetectionHit;
pub use detect::DetectionSignal;
pub use evidence::excerpt;
pub use evidence::line_at;
pub use language_drift::DriftRatio;
pub use language_drift::LanguageDriftMonitor;
pub use language_drift::scan_ratio;
pub use language_mixed::LanguageMixedMonitor;
pub use language_mixed::MixedSpan;
pub use language_mixed::scan_mixed_spans;
pub use monitor_rule::RULE_LANGUAGE_DRIFT_RATIO;
pub use monitor_rule::RULE_LANGUAGE_MIX_FOREIGN_SCRIPT;
pub use monitor_rule::RULE_REPEATED_SPAN;
pub use monitor_rule::RULE_TOOL_CALL_REPEATED;
pub use repetition::RepetitionCandidate;
pub use repetition::RepetitionMonitor;
pub use task::MonitorFeed;
pub use task::MonitorWire;
pub use tool_repeat::ToolRepeatMonitor;
pub use r#trait::Monitor;
