//! 영어 감시 문구. 4종 감시기의 감지 이벤트 문구를 한곳에 모음.

/// 언어 혼합 감지 이벤트 문구.
pub const MONITOR_DETECT_LANGUAGE_MIX: &str =
    "Foreign scripts (Hanja or kana) detected in a target-language sentence";

/// 언어 이탈 감지 이벤트 문구.
pub const MONITOR_DETECT_LANGUAGE_DRIFT: &str =
    "The script ratio of a narrative sentence passed the threshold";

/// 글자 반복 감지 이벤트 문구.
pub const MONITOR_DETECT_CHAR_REPETITION: &str = "Repeated characters or suffixes detected";

/// 도구 호출 반복 감지 이벤트 문구.
pub const MONITOR_DETECT_TOOL_REPEAT: &str =
    "The same tool was called with the same arguments in a row";
