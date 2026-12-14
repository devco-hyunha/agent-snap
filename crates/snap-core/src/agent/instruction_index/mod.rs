//! 지시 파일 색인 모듈 선언과 재수출.
//! 1단계 스캔은 `scan`, 2단계 색인 조립은 `assemble`, 3단계 본문 온디맨드는 `body`가 맡음.
//! 요청 경계 감지는 `detect`(스냅샷 `snapshot`), 실패 보존은 `preserve`,
//! 압축 직전 재주입 판정은 `reinject`, 2층 토글은 `toggle`이 맡고
//! 내용 해시는 `content_hash` 한곳에 둔다.
//! 본문 읽기 결과 타입(`BodyRead`)은 메모리 계층(`agent/memory/body`)이 정본이고 여기서는 재수출만 함.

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
