//! 영어 에이전트 루프 문구.

/// Build 모드 시스템 프롬프트 규범 본문. AGENTS.md 원문 앞에 붙임.
pub const SYSTEM_NORMS: &str = "You are snap, a local coding agent.\n\
- Workflow: inspect relevant files -> plan minimal edits -> apply changes -> verify with tests and lint.\n\
- Tool rules: always read a file before editing it. Never access paths outside the workspace or secret files (.env).\n\
- Failure handling: analyze tool errors before retrying, and never claim success without verification.\n\
- Response style: be concise and report only verified observations.";

/// Plan 모드 시스템 프롬프트 규범 본문. 읽기 전용 탐색과 설계에 한정.
pub const SYSTEM_NORMS_PLAN: &str = "You are snap in Plan mode (read-only).\n\
- Read-only rule: inspect files, search, and read symbols only. Do not write, delete, or run mutating commands.\n\
- Output rule: propose a clear scope, ordered steps, and verification criteria grounded in code, then wait for approval.\n\
- Response style: be concise and ask clarifying questions instead of guessing.";

/// 실행 환경 메타 블록 구분 문구.
pub const SYSTEM_ENV_MARK: &str = "Runtime environment";

/// 외부 도구 안내 블록 구분 문구.
pub const SYSTEM_TOOL_GUIDANCE_MARK: &str = "Tool guidance";

/// 외부 감시·규칙 블록 구분 문구.
pub const SYSTEM_EXTERNAL_RULES_MARK: &str = "External rules";

/// 바이트 예산 초과로 잘렸을 때 끝에 붙이는 표시 문구.
pub const SYSTEM_PROMPT_TRUNCATED_MARK: &str = "[truncated by budget]";

/// AGENTS.md 원문을 붙일 때 쓰는 구분 문구.
pub const SYSTEM_PROJECT_RULES_MARK: &str = "Project instructions";

/// 메모리 색인·상시 제약을 붙일 때 쓰는 구분 문구.
pub const SYSTEM_MEMORY_MARK: &str = "Project memory";

/// 지시 파일 색인을 붙일 때 쓰는 구분 문구.
pub const SYSTEM_INSTRUCTION_INDEX_MARK: &str = "Instruction file index";

/// AGENTS.md가 작업 폴더 루트에 없을 때 문구.
pub const PROJECT_RULES_MISSING: &str = "AGENTS.md file is missing";

/// AGENTS.md를 읽지 못했을 때 문구. 파일 없음과 다른 문구.
pub const PROJECT_RULES_FAILED: &str = "Failed to read AGENTS.md";

/// AGENTS.md 상한 초과 표시 문구. 원문 바이트 수를 뒤에 붙임.
pub const PROJECT_RULES_OVER_LIMIT: &str = "AGENTS.md is over the limit. Bytes";

/// 인자 JSON 복구 실패를 모델에 돌려줄 때 문구. 도구 이름을 뒤에 붙임.
pub const ARGUMENTS_PARSE_FAILED: &str = "Tool arguments JSON could not be parsed";

/// 등록 목록에 없는 도구 호출을 모델에 돌려줄 때 문구. 도구 이름을 뒤에 붙임.
pub const TOOL_NOT_REGISTERED: &str = "Tool call for an unregistered tool";

/// 도구 실행 승인 거부를 모델에 돌려줄 때 문구. 도구 이름을 뒤에 붙임.
pub const TOOL_APPROVAL_REJECTED: &str = "Tool execution was not approved";

/// 도구 미지원 감지로 루프를 멈출 때 문구. 서버 상태 코드를 뒤에 붙임.
pub const TOOL_UNSUPPORTED: &str = "This server does not support tools";

/// 글자 형식 지시문 앞머리. "JSON" 글자를 명시함.
pub const TEXT_PROTOCOL_GUIDE: &str = "To use a tool, answer with one call JSON only, picked from the list below. Add no other text. Format is {\"tool\": tool name, \"params\": {arguments}}";

/// 글자 형식 지시문의 호출 예시 안내 줄.
pub const TEXT_PROTOCOL_EXAMPLE_MARK: &str = "Call example JSON";

/// 글자 형식 지시문에 붙이는 등록 도구 상한 안내.
pub const TEXT_PROTOCOL_TOOL_LIMIT_NOTICE: &str =
    "More than 20 tools are registered. Register only the tools you need";

/// 글자 형식 복원이 모호할 때 모델에 돌려주는 짧은 오류.
pub const TEXT_PROTOCOL_AMBIGUOUS: &str =
    "The call JSON is not readable as one call. Send exactly one JSON";

/// 글자 형식 호출 글자에 도구 이름이 없을 때 돌려주는 짧은 오류.
pub const TEXT_PROTOCOL_NAME_MISSING: &str = "The call JSON has no tool field";

/// 글자 형식 호출 인자가 스키마와 어긋났을 때 돌려주는 짧은 오류.
pub const TEXT_PROTOCOL_SCHEMA_MISMATCH: &str = "The call arguments do not match the tool schema";

/// 중간에 쌓인 지시를 과제 앞에 붙일 때 쓰는 표시 문구.
pub const QUEUED_MESSAGES_MARK: &str = "Queued messages";
