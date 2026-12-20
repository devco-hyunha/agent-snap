//! 대화형 턴 조립 묶음. 세션 준비→감시 배선 클라이언트→턴 실행→표시 순서만 이음.
//! 재시도·지표 기록·입력 판정 정본은 코어(`run`·`agent::chat`)가 맡고 여기서는 조립만 함.

pub mod client_pass;
pub mod delta_display;
pub mod turn;
