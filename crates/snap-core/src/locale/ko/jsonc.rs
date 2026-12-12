//! 한국어 JSONC 해석 문구.
/// JSONC 해석에 실패했을 때 문구. 줄 번호만 붙임.
pub const JSONC_PARSE_FAILED: &str = "JSONC를 해석할 수 없습니다";

/// 최상위 값이 객체가 아닐 때 문구. 값은 붙이지 않음.
pub const JSONC_ROOT_NOT_OBJECT: &str = "JSONC의 최상위 값은 객체여야 합니다";

/// 알맞은 인코딩으로 열지 못했을 때 문구. 인코딩 이름만 붙임.
pub const JSONC_ENCODING_UNSUPPORTED: &str =
    "인코딩을 정할 수 없어 열지 않았습니다. UTF-8로 저장하세요";
