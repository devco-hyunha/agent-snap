//! 한국어 에이전트 루프 문구.

/// 시스템 프롬프트 규범 본문. AGENTS.md 원문 앞에 붙임.
pub const SYSTEM_NORMS: &str =
    "너는 코딩 과제 수행 에이전트다. 주어진 도구만 쓰고, 마지막에는 최종 답을 한 문장으로 남긴다.";

/// AGENTS.md 원문을 붙일 때 쓰는 구분 문구.
pub const SYSTEM_PROJECT_RULES_MARK: &str = "프로젝트 지시";

/// 인자 JSON 복구 실패를 모델에 돌려줄 때 문구. 도구 이름을 뒤에 붙임.
pub const ARGUMENTS_PARSE_FAILED: &str = "도구 인자 JSON을 해석할 수 없습니다";

/// 등록 목록에 없는 도구 호출을 모델에 돌려줄 때 문구. 도구 이름을 뒤에 붙임.
pub const TOOL_NOT_REGISTERED: &str = "등록되지 않은 도구 호출입니다";

/// 도구 실행 승인 거부를 모델에 돌려줄 때 문구. 도구 이름을 뒤에 붙임.
pub const TOOL_APPROVAL_REJECTED: &str = "도구 실행이 승인되지 않았습니다";

/// 도구 미지원 감지로 루프를 멈출 때 문구. 서버 상태 코드를 뒤에 붙임.
pub const TOOL_UNSUPPORTED: &str = "이 서버는 도구를 지원하지 않습니다";
