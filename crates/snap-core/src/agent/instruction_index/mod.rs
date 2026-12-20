//! 지시 파일 색인 모듈 선언과 재수출.
//! 스캔·색인 조립·본문 온디맨드·경계 감지·실패 보존·재주입 판정·토글·해시는 각 파일, `BodyRead`는 메모리 계층이 정본.

pub mod assemble;
pub mod body;
pub mod content_hash;
pub mod detect;
pub mod preserve;
pub mod reinject;
pub mod scan;
pub mod snapshot;
pub mod toggle;
pub mod types;

pub use crate::agent::memory::body::BodyRead;
pub use assemble::IndexAssemble;
pub use assemble::assemble_index;
pub use body::load_body;
pub use content_hash::content_hash;
pub use detect::detect_changes;
pub use preserve::LastGood;
pub use preserve::keep_last_good;
pub use reinject::ReinjectCheck;
pub use reinject::needs_reinjection;
pub use scan::scan_instructions;
pub use snapshot::Snapshot;
pub use toggle::SessionOverride;
pub use toggle::ToggleVerdict;
pub use toggle::resolve_toggle;
pub use types::ChangeKind;
pub use types::IndexChange;
pub use types::IndexEntry;
