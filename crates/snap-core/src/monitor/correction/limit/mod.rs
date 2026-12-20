//! 교정 제한 표시 묶음. 상한 초과 표시와 감지 끊기 표시를 파일로 나눔.

mod break_flag;
mod flag;

pub use break_flag::BreakFlag;
pub use flag::LimitExceededFlag;

// 끊기 표시 손 별칭은 형제 파일 `correction/events`가 정본(감싼기·배선이 함께 씀).
