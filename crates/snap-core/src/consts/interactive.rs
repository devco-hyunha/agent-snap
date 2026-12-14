//! 대화형 루프 연결부 상수. 서브명령 이름과 턴 지표 한도만 둠(문구는 `locale/`이 정본).

/// 대화형 루프 서브명령 이름.
pub const CHAT_SUBCOMMAND: &str = "chat";

/// 대화형 루프 턴 지표에 남기는 최근 결과 수. 새 결과는 앞에 붙고 이 수를 넘으면 오래된 것은 버림.
pub const TURN_METRICS_KEEP: usize = 10;
