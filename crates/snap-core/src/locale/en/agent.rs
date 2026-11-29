//! 영어 에이전트 루프 문구.

/// 시스템 프롬프트 규범 본문. AGENTS.md 원문 앞에 붙임.
pub const SYSTEM_NORMS: &str = "You are a coding task agent. Use only the provided tools, and end with a one-sentence final answer.";

/// AGENTS.md 원문을 붙일 때 쓰는 구분 문구.
pub const SYSTEM_PROJECT_RULES_MARK: &str = "Project instructions";

/// 인자 JSON 복구 실패를 모델에 돌려줄 때 문구. 도구 이름을 뒤에 붙임.
pub const ARGUMENTS_PARSE_FAILED: &str = "Tool arguments JSON could not be parsed";

/// 등록 목록에 없는 도구 호출을 모델에 돌려줄 때 문구. 도구 이름을 뒤에 붙임.
pub const TOOL_NOT_REGISTERED: &str = "Tool call for an unregistered tool";

/// 도구 실행 승인 거부를 모델에 돌려줄 때 문구. 도구 이름을 뒤에 붙임.
pub const TOOL_APPROVAL_REJECTED: &str = "Tool execution was not approved";

/// 도구 미지원 감지로 루프를 멈출 때 문구. 서버 상태 코드를 뒤에 붙임.
pub const TOOL_UNSUPPORTED: &str = "This server does not support tools";
