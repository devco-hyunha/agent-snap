//! 한국어 에이전트 루프 문구.

/// 시스템 프롬프트 규범 본문. AGENTS.md 원문 앞에 붙임.
pub const SYSTEM_NORMS: &str =
    "너는 코딩 과제 수행 에이전트야. 주어진 도구만 써라. 마지막에 최종 답을 한 문장으로 남겨라.";

/// AGENTS.md 원문을 붙일 때 쓰는 구분 문구.
pub const SYSTEM_PROJECT_RULES_MARK: &str = "프로젝트 지시";

/// 메모리 색인·상시 제약을 붙일 때 쓰는 구분 문구.
pub const SYSTEM_MEMORY_MARK: &str = "프로젝트 메모리";

/// 지시 파일 색인을 붙일 때 쓰는 구분 문구.
pub const SYSTEM_INSTRUCTION_INDEX_MARK: &str = "지시 파일 색인";

/// AGENTS.md가 작업 폴더 루트에 없을 때 문구.
pub const PROJECT_RULES_MISSING: &str = "AGENTS.md 파일이 없습니다";

/// AGENTS.md를 읽지 못했을 때 문구. 파일 없음과 다른 문구.
pub const PROJECT_RULES_FAILED: &str = "AGENTS.md를 읽을 수 없습니다";

/// AGENTS.md 상한 초과 표시 문구. 원문 바이트 수를 뒤에 붙임.
pub const PROJECT_RULES_OVER_LIMIT: &str = "AGENTS.md 상한을 넘긴 파일입니다. 바이트 수";

/// 인자 JSON 복구 실패를 모델에 돌려줄 때 문구. 도구 이름을 뒤에 붙임.
pub const ARGUMENTS_PARSE_FAILED: &str = "도구 인자 JSON을 해석할 수 없습니다";

/// 등록 목록에 없는 도구 호출을 모델에 돌려줄 때 문구. 도구 이름을 뒤에 붙임.
pub const TOOL_NOT_REGISTERED: &str = "등록되지 않은 도구 호출입니다";

/// 도구 실행 승인 거부를 모델에 돌려줄 때 문구. 도구 이름을 뒤에 붙임.
pub const TOOL_APPROVAL_REJECTED: &str = "도구 실행이 승인되지 않았습니다";

/// 도구 미지원 감지로 루프를 멈출 때 문구. 서버 상태 코드를 뒤에 붙임.
pub const TOOL_UNSUPPORTED: &str = "이 서버는 도구를 지원하지 않습니다";

/// 글자 형식 지시문 앞머리. "JSON" 글자를 명시함.
pub const TEXT_PROTOCOL_GUIDE: &str = "도구를 쓰려면 아래 목록에서 골라. 호출 JSON 한 개만 답해. 다른 글자나 설명은 붙이지 마. 형식은 {\"tool\": 도구이름, \"params\": {인자}}";

/// 글자 형식 지시문의 호출 예시 안내 줄.
pub const TEXT_PROTOCOL_EXAMPLE_MARK: &str = "호출 예시 JSON";

/// 글자 형식 지시문에 붙이는 등록 도구 상한 안내.
pub const TEXT_PROTOCOL_TOOL_LIMIT_NOTICE: &str =
    "등록된 도구가 20개를 넘었습니다. 필요한 도구만 골라 등록하세요";

/// 글자 형식 복원이 모호할 때 모델에 돌려주는 짧은 오류.
pub const TEXT_PROTOCOL_AMBIGUOUS: &str =
    "호출 JSON을 한 개로 알아볼 수 없습니다. JSON 한 개만 보내세요";

/// 글자 형식 호출 글자에 도구 이름이 없을 때 돌려주는 짧은 오류.
pub const TEXT_PROTOCOL_NAME_MISSING: &str = "호출 JSON에 tool 칸이 없습니다";

/// 글자 형식 호출 인자가 스키마와 어긋났을 때 돌려주는 짧은 오류.
pub const TEXT_PROTOCOL_SCHEMA_MISMATCH: &str = "호출 인자가 도구 스키마와 맞지 않습니다";

/// 중간에 쌓인 지시를 과제 앞에 붙일 때 쓰는 표시 문구.
pub const QUEUED_MESSAGES_MARK: &str = "중간 지시";
