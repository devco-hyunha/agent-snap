//! 한국어 서버 문구. 인증 판단·자격 읽기 실패·세션 라우트 신호 변환만 둠.

/// 루프백 주소가 아닌 주소를 받았을 때 문구. 값은 붙이지 않음.
pub const AUTH_POLICY_NOT_LOOPBACK: &str =
    "서버 바인딩 주소를 루프백 또는 외부 IP 형식으로 해석할 수 없습니다";

/// 외부 바인딩인데 켜기 설정이 꺼져 있을 때 문구.
pub const AUTH_POLICY_TOKEN_REQUIRED: &str =
    "외부 바인딩은 allow_external 설정으로 켠 뒤 토큰 인증을 함께 사용해야 합니다";

/// 토큰이 없을 때 문구.
pub const AUTH_TOKEN_MISSING: &str = "서버 토큰이 없습니다. 자격 파일 또는 환경 변수에 두세요";

/// 토큰이 비어 있을 때 문구.
pub const AUTH_TOKEN_EMPTY: &str = "서버 토큰이 비어 있습니다";

/// 환경 변수와 자격 파일의 토큰이 다를 때 문구. 값은 붙이지 않음.
pub const AUTH_TOKEN_MISMATCH: &str = "환경 변수 토큰과 자격 파일 토큰이 서로 다릅니다";

/// 토큰 판정 거부 문구. 일치 여부를 밝히지 않고 거부만 밝힘.
pub const AUTH_REJECTED: &str = "토큰이 일치하지 않아 요청을 거부했습니다";

/// `Authorization` 헤더가 없을 때 문구.
pub const AUTH_HEADER_MISSING: &str = "Authorization 헤더가 없습니다";

/// `Bearer` 접두가 없을 때 문구. 값은 붙이지 않음.
pub const AUTH_HEADER_SCHEME: &str = "Bearer 접두 형식의 토큰이 아닙니다";

/// 자격 파일 구조 검증 실패 문구. 경로만 붙임.
pub const AUTH_TOKEN_SHAPE_FAILED: &str = "자격 파일의 server_token 형식이 올바르지 않습니다";

/// 세션 라우트 요청 본문을 해석하지 못했을 때 문구.
pub const SESSION_BODY_FAILED: &str = "요청 본문을 해석할 수 없습니다";

/// 세션 라우트 프로젝트 경로가 비어 있을 때 문구.
pub const SESSION_PROJECT_MISSING: &str = "요청 본문에 project 폴더 경로가 없습니다";

/// 승인 결정 요청 본문을 해석하지 못했을 때 문구.
pub const APPROVAL_BODY_FAILED: &str = "결정 요청 본문을 해석할 수 없습니다";

/// 승인 결정 값이 허락·거부 중 하나일 때 문구.
pub const APPROVAL_DECISION_INVALID: &str = "결정 값은 allow 또는 deny 중 하나여야 합니다";
