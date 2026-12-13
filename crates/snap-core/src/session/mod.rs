//! 세션 저장·이어 가기 모듈 선언과 재수출.
//! 저장은 `store`, 이어 가기는 `resume`, 대화 재조립은 `conversation`,
//! 턴 지표는 `metrics`, 입력 토큰 추정은 `estimate`, 기록 가리기는 `redact`,
//! 로그 가리기는 `log`, 지목·범위는 `address`가 맡는다.

mod address;
mod conversation;
mod estimate;
mod log;
mod metrics;
mod record;
pub mod redact;
mod resume;
mod state;
mod store;

pub use address::AddressError;
pub use address::AddressResult;
pub use address::address_session;
pub use address::check_project_dir;
pub use address::list_sessions;
pub use conversation::conversation_of;
pub use estimate::estimate_prompt_tokens;
pub use log::append_log_line;
pub use metrics::ConversationMetrics;
pub use metrics::SessionMetrics;
pub use metrics::conversation_metrics;
pub use metrics::session_metrics;
pub use record::StoredTurn;
pub use redact::RecordRedactor;
pub use redact::redact_text;
pub use resume::ResumeError;
pub use resume::ResumeResult;
pub use resume::resume_session;
pub use state::SessionState;
pub use state::SessionStateError;
pub use state::state_file_in;
pub use state::state_markdown;
pub use state::write_state;
pub use store::SessionStoreError;
pub use store::append_turn;
pub use store::session_dir_in;
pub use store::session_file_in;
