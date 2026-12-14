//! 한국어 대화형 루프 문구. 루프 진입·입력 대기·턴 끝 표시 문구만 둠.

/// 대화형 루프 시작 표시 문구. 입력 안내를 뒤에 붙임.
pub const CHAT_STARTED: &str =
    "대화형 채팅을 시작했습니다. 메시지를 쓰고 Enter를 누르세요. 빈 줄이나 /exit로 끝냄";

/// 입력 대기 표시 문구. 매 입력 대기 전에 보여 줌.
pub const CHAT_INPUT_PROMPT: &str = "> ";

/// 빈 입력으로 대화를 끝낼 때 표시 문구.
pub const CHAT_ENDED: &str = "대화를 끝냈습니다";

/// 턴 실패 표시 문구. 실패 이유를 뒤에 붙임.
pub const CHAT_TURN_FAILED: &str = "턴이 실패했습니다: {}";

/// 턴 지표 한 줄 표시 문구. 지표 요약 문구를 뒤에 붙임.
pub const CHAT_TURN_METRICS: &str = "턴: {}";

/// 턴 지표 한 행 문구. 자리: 모델 이름, 토큰 수, 결과 문구. 형식 전체가 언어별 값.
pub const CHAT_TURN_METRIC_LINE: &str = "{} — 토큰 {} — {}";

/// 턴 결과 문구: 정상 종료.
pub const CHAT_OUTCOME_ANSWERED: &str = "정상 종료";

/// 턴 결과 문구: 반복 상한 도달.
pub const CHAT_OUTCOME_TURN_LIMIT: &str = "반복 상한 도달";

/// 턴 결과 문구: 전송 오류.
pub const CHAT_OUTCOME_FAILED: &str = "전송 오류";

/// 턴 결과 문구: 도구 미지원.
pub const CHAT_OUTCOME_UNSUPPORTED: &str = "도구 미지원";

/// 턴 결과 문구: 사용자 취소.
pub const CHAT_OUTCOME_CANCELLED: &str = "사용자 취소";
