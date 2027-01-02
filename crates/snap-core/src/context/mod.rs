//! 컨텍스트 저널·상태 블록·회수 모듈.

pub mod index_runtime;
mod index_runtime_types;
pub mod journal;
pub mod recall;
pub mod state_block;
pub mod turn_hook;

pub use index_runtime::InstructionIndexBoard;
pub use index_runtime_types::IndexBoundarySync;

pub use journal::JournalError;
pub use journal::JournalInput;
pub use journal::JournalKind;
pub use journal::JournalRow;
pub use journal::JournalStore;
pub use journal::JsonlJournalStore;
pub use recall::RecallHit;
pub use recall::search_journal;
pub use state_block::render_state_block;
pub use turn_hook::record_turn_prompt;
pub use turn_hook::state_block_supplement;
