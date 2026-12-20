//! 지시 관련 묶음. 요청 경계 갱신 창구 `connect`(재료 타입 `connect_types`),
//! 사용자 지시 최상위 배치 `top`이 맡음.

pub mod connect;
mod connect_types;
pub mod top;

pub use connect::refresh_instructions;
pub use connect_types::InstructionConnectOutcome;
pub use connect_types::InstructionConnectState;
pub use connect_types::LastGoodRow;
pub use top::InstructionBlock;
pub use top::InstructionKind;
pub use top::assemble_top_first;
