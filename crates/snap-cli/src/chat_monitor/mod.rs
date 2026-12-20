//! 대화형 델타 감시 배선 묶음. 표시 훅·모드별 체제·상한 알림·턴 이벤트 창구를 파일로 나눔.
//! 감시 태스크는 코어 `MonitorWire`가 맡고, 세션 경로 정본은 코어 `session`이 맡음.

pub mod delta_hook;
pub mod mode_set;
pub mod notice;
pub mod turn_log;
