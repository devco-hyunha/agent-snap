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

/// 세션 라우트 이름이 비어 있을 때 문구.
pub const SESSION_NAME_MISSING: &str = "요청 본문에 name 이름이 없습니다";

/// 턴 라우트 프롬프트가 비어 있을 때 문구.
pub const TURN_PROMPT_MISSING: &str = "요청 본문에 prompt 과제 문장이 없습니다";

/// 턴 실행 중 모델을 준비하지 못했을 때 문구.
pub const TURN_PREPARE_FAILED: &str = "턴 실행에 필요한 모델을 준비할 수 없습니다";

/// 턴 실행 결과가 저장되지 못했을 때 문구.
pub const TURN_STORE_FAILED: &str = "턴 실행 결과를 저장할 수 없습니다";

/// 승인 결정 요청 본문을 해석하지 못했을 때 문구.
pub const APPROVAL_BODY_FAILED: &str = "결정 요청 본문을 해석할 수 없습니다";

/// 중간 지시 요청 본문을 해석하지 못했을 때 문구.
pub const QUEUE_BODY_FAILED: &str = "지시 요청 본문을 해석할 수 없습니다";

/// 중간 지시 문장이 비어 있을 때 문구.
pub const QUEUE_MESSAGE_MISSING: &str = "요청 본문에 지시 문장이 없습니다";

/// 중간 지시 큐가 가득 찼을 때 문구. 한도 수치는 붙이지 않음.
pub const QUEUE_FULL: &str = "지시 큐가 가득 차서 새 지시를 받지 못했습니다";

/// 인라인 코멘트 큐 주입 접두. 코멘트를 세션 지시 큐에 시스템 메시지로 주입할 때 앞에 붙임.
pub const DIFF_COMMENT_QUEUE_PREFIX: &str = "[인라인 코멘트]";

/// 승인 결정 값이 허락·거부 중 하나일 때 문구.
pub const APPROVAL_DECISION_INVALID: &str = "결정 값은 allow 또는 deny 중 하나여야 합니다";

/// 바인딩 주소를 IP로 해석하지 못했을 때 문구.
pub const BIND_ADDRESS_FAILED: &str = "서버 바인딩 주소를 IP 형식으로 해석할 수 없습니다";

/// 외부 바인딩인데 켜기 설정이 꺼져 있을 때 문구.
pub const BIND_EXTERNAL_DISABLED: &str = "외부 바인딩은 allow_external 설정으로 켜야 합니다";

/// 외부 바인딩인데 토큰이 없을 때 문구.
pub const BIND_TOKEN_REQUIRED: &str = "외부 바인딩은 토큰이 있어야 시작할 수 있습니다";

/// TLS 재료를 읽거나 발급하지 못했을 때 문구.
pub const BIND_TLS_FAILED: &str = "TLS 재료를 준비하지 못했습니다";

/// 수신 소스를 열지 못했을 때 문구.
pub const BIND_LISTEN_FAILED: &str = "수신 소스를 열지 못했습니다";

/// 런타임을 만들지 못했을 때 문구.
pub const BIND_RUNTIME_FAILED: &str = "비동기 런타임을 만들지 못했습니다";

/// 토큰을 자격 창구에서 읽지 못했을 때 문구.
pub const TOKEN_CREDENTIAL_FAILED: &str = "자격 창구에서 토큰을 읽지 못했습니다";

/// 재발급용 난수를 만들지 못했을 때 문구.
pub const TOKEN_RANDOM_FAILED: &str = "재발급용 난수를 만들지 못했습니다";

/// 캐시 폴더를 만들지 못했을 때 문구.
pub const TLS_FOLDER_FAILED: &str = "TLS 캐시 폴더를 만들지 못했습니다";

/// 캐시 파일을 읽거나 해석하지 못했을 때 문구.
pub const TLS_CACHE_UNREADABLE: &str = "TLS 캐시 파일을 읽지 못했습니다";

/// 개인키·인증서를 쓰지 못했을 때 문구.
pub const TLS_CACHE_WRITE_FAILED: &str = "TLS 캐시 파일을 쓰지 못했습니다";

/// 새 인증서를 발급하지 못했을 때 문구.
pub const TLS_ISSUE_FAILED: &str = "인증서를 발급하지 못했습니다";

/// 턴 첨부 안내 접두. 미첨부 사유 문구 앞에 한 번 붙임.
pub const ATTACHMENT_MARK: &str = "[첨부]";

/// base64로 디코딩하지 못했다는 문구.
pub const ATTACHMENT_BASE64_FAILED: &str = "첨부를 base64로 디코딩할 수 없어 빼했습니다";

/// png·jpeg·gif·webp가 아니라는 문구.
pub const ATTACHMENT_UNSUPPORTED_TYPE: &str = "이미지(png·jpeg·gif·webp)가 아닌 첨부는 빼했습니다";

/// 이미지 상한을 넘겨서 빼했다는 문구. 크기 수치는 붙이지 않음.
pub const ATTACHMENT_OVER_LIMIT: &str = "이미지 크기가 기준을 넘어 빼했습니다";

/// 사이드 채팅 문장이 비어 있을 때 문구.
pub const SIDE_MESSAGE_MISSING: &str = "요청 본문에 사이드 메시지 문장이 없습니다";

/// 사이드 채팅 모델을 준비하지 못했을 때 문구.
pub const SIDE_PREPARE_FAILED: &str = "사이드 채팅에 필요한 모델을 준비할 수 없습니다";

/// 사이드 채팅 결과를 저장하지 못했을 때 문구.
pub const SIDE_STORE_FAILED: &str = "사이드 채팅 결과를 저장할 수 없습니다";
