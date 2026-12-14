//! /compact 2단 압축 모듈 선언과 재수출.
//! 1단 잘라내기는 `prune`, 제약 레지스트리는 `constraints`, 반복 제어는 `attempts`,
//! 요약 검증은 `summary`, 상한 묶음은 `limits`, 결과 타입은 `types`, 조립은 `pipeline`이 맡음.

pub mod attempts;
pub mod constraints;
pub mod limits;
pub mod pipeline;
pub mod prune;
pub mod summary;
pub mod types;

pub use attempts::AttemptState;
pub use constraints::ConstraintRegistry;
pub use limits::PruneLimits;
pub use pipeline::compact_pipeline;
pub use prune::PruneResult;
pub use prune::prune_old_tool_outputs;
pub use summary::SummaryProblem;
pub use summary::TEMPLATE_SECTIONS;
pub use summary::problem_text;
pub use summary::validate_summary;
pub use types::CompactFailure;
pub use types::CompactOutcome;
