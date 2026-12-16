//! 한국어 감시 문구. 4종 감시기의 감지 이벤트 문구를 한곳에 모음.

/// 언어 혼합 감지 이벤트 문구.
pub const MONITOR_DETECT_LANGUAGE_MIX: &str = "대상 언어 문장에서 한자·가나가 감지되었습니다";

/// 언어 이탈 감지 이벤트 문구.
pub const MONITOR_DETECT_LANGUAGE_DRIFT: &str = "서술 문장의 문자 체계 비율이 기준을 넘었습니다";

/// 글자 반복 감지 이벤트 문구.
pub const MONITOR_DETECT_CHAR_REPETITION: &str = "같은 글자·접미 반복이 감지되었습니다";

/// 도구 호출 반복 감지 이벤트 문구.
pub const MONITOR_DETECT_TOOL_REPEAT: &str =
    "같은 도구를 같은 인자로 연속 호출하는 패턴이 감지되었습니다";
