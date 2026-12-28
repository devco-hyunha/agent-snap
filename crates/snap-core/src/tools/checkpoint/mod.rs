//! 체크포인트 모듈 선언과 재수출.
//! 파일 변화 전 상태 기록·되돌리기 승인 경로를 책임별 파일로 나눔.

pub(crate) mod location;
pub(crate) mod mode;
pub(crate) mod record;
pub(crate) mod restore;
pub(crate) mod shadow;
pub(crate) mod state;
pub(crate) mod summary;
pub(crate) mod tool;

pub use mode::RestoreMode;
pub use mode::parse_restore_mode;
pub use record::record_before_write;
pub use restore::restore_now;
pub use restore::restore_with_mode;
pub use state::CheckpointEntry;
pub use state::CheckpointStore;
pub use summary::CheckpointSummary;
pub use tool::CheckpointTool;
