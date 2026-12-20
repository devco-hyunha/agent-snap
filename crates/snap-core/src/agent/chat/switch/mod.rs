//! 모델 교체 묶음. 상태 `state`, 창 재계산 판정 `window`, 뒤 처리 조립 `assemble`이 맡음.

pub mod assemble;
pub mod state;
pub mod window;

pub use assemble::SwitchHandle;
pub use assemble::handle_model_switch;
pub use assemble::state_of;
pub use assemble::switch_notices;
pub use state::ModelSwitch;
pub use state::selection_keys;
pub use state::switch_failed_text;
pub use window::SwitchVerdict;
pub use window::precompact_needed;
pub use window::verdict_for;
