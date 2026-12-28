//! /compact 압축 모듈 선언과 재수출.
//! 잘라내기 `prune`, 제약 `constraints`, 반복 `attempts`, 요약 `summary`, 상한 `limits`, 타입 `types`, 조립 `pipeline`이 맡음.
//! 실행 창구는 연결 `connect`, 재료 `material`, 알림 `notice`, 교체 `replace`, 실행 조립 `run`이 맡음.

pub mod attempts;
pub mod connect;
pub mod constraints;
pub mod fallback;
pub mod history;
mod history_fit;
pub mod limits;
pub mod material;
pub mod notice;
pub mod pipeline;
pub mod prune;
mod replace;
pub mod run;
pub mod summary;
pub mod types;

pub use attempts::AttemptState;
pub use connect::CompactConnectFailure;
pub use connect::CompactConnectOutcome;
pub use connect::connect_failure_of;
pub use connect::run_compact;
pub use constraints::ConstraintRegistry;
pub use fallback::template_summary_of;
pub use history::compact_prior_turns;
pub use history::compact_session_turns;
pub use history::record_from_turns;
pub use limits::PruneLimits;
pub use material::compact_notices_for_session;
pub use notice::compact_failure_notices;
pub use notice::compact_failure_reason;
pub use notice::compact_notices;
pub use pipeline::compact_pipeline;
pub use prune::PruneResult;
pub use prune::prune_old_tool_outputs;
pub use run::CompactRequest;
pub use run::CompactRun;
pub use run::compact_result_notices;
pub use run::run_compact_command;
pub use summary::SummaryProblem;
pub use summary::TEMPLATE_SECTIONS;
pub use summary::problem_text;
pub use summary::validate_summary;
pub use types::CompactFailure;
pub use types::CompactOutcome;
