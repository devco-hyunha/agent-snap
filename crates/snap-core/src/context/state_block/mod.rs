//! `<snap_state>` 결정론적 상태 블록 모듈.

pub mod budget;
pub mod cap;
pub mod render;
pub mod score;
pub mod select;
pub mod types;

pub use render::render_state_block;
pub use score::compute_score;
pub use score::decay_factor;
pub use score::repeat_bonus;
pub use select::select_candidates;
pub use types::ScoredCandidate;
pub use types::StateSection;
