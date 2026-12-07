//! 한국어 승인 규칙 문구. 규칙 저장 거부와 규칙 파일 문구를 한곳에 모음.

/// 규칙에 비밀 조각이 있어 저장을 거부할 때 문구. 값은 밝히지 않음.
pub const RULES_SAVE_SECRET_REJECTED: &str = "비밀 조각이 든 규칙은 저장하지 않습니다";

/// 규칙 파일을 쓰거나 만들지 못했을 때 문구.
pub const RULES_SAVE_FAILED: &str = "규칙 파일을 저장할 수 없습니다";

/// 규칙 파일을 읽지 못했을 때 문구.
pub const RULES_SAVE_READ_FAILED: &str = "규칙 파일을 읽을 수 없습니다";

/// 규칙 형식이 올바르지 않을 때 문구.
pub const RULES_SHAPE_REJECTED: &str = "규칙 파일 형식이 올바르지 않습니다";
