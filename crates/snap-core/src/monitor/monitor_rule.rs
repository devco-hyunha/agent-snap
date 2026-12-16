//! 감지 규칙 이름 상수. 신호에 담기는 판정 규칙 식별자 자리.

/// 언어 혼합 규칙 이름.
pub const RULE_LANGUAGE_MIX_FOREIGN_SCRIPT: &str = "language_mixed_foreign_script";

/// 언어 이탈 규칙 이름.
pub const RULE_LANGUAGE_DRIFT_RATIO: &str = "language_drift_ratio";

/// 글자·접미 반복 규칙 이름.
pub const RULE_REPEATED_SPAN: &str = "repeated_span";

/// 도구 호출 반복 규칙 이름.
pub const RULE_TOOL_CALL_REPEATED: &str = "tool_call_repeated";
