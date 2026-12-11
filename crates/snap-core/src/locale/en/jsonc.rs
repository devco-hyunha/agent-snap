//! 영어 JSONC 해석 문구.
/// JSONC 해석에 실패했을 때 문구. 줄 번호만 붙임.
pub const JSONC_PARSE_FAILED: &str = "Failed to parse JSONC";

/// 최상위 값이 객체가 아닐 때 문구. 값은 붙이지 않음.
pub const JSONC_ROOT_NOT_OBJECT: &str = "Top-level JSONC value must be an object";

/// 알맞은 인코딩으로 열지 못했을 때 문구. 인코딩 이름만 붙임.
pub const JSONC_ENCODING_UNSUPPORTED: &str =
    "Cannot open file with an unknown encoding; save it as UTF-8";
