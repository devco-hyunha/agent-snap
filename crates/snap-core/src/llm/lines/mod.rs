//! 줄 재결합. 바이트 조각을 완성 줄로 바꾸고 잘린 꼬리는 다음 조각에 넘김.
mod events;
mod reassemble;
mod split;

pub use events::LineState;
pub use reassemble::Lines;
