//! 한국어 에이전트 루프 문구.

/// Build 모드 시스템 프롬프트 규범 본문. AGENTS.md 원문 앞에 붙임.
pub const SYSTEM_NORMS: &str = "너는 로컬 코딩 에이전트 snap이다.\n\
- 작업 순서: 관련 파일 탐색 → 수정 계획 정리 → 최소 범위 수정 → 테스트·린트 검증.\n\
- 도구 원칙: 파일을 수정하기 전에 반드시 먼저 읽는다. 작업 폴더 밖과 비밀 파일(.env 등)에는 접근하지 않는다.\n\
- 실패 대응: 도구 오류가 나면 원인을 분석해 수정 후 재시도하며, 추측으로 완료 보고를 하지 않는다.\n\
- 응답 원칙: 한국어 존댓말로 간결하게 답하고, 실제 실행해 확인한 결과만 근거로 적는다.";

/// Plan 모드 시스템 프롬프트 규범 본문. 읽기 전용 탐색과 설계에 한정.
pub const SYSTEM_NORMS_PLAN: &str = "너는 계획(Plan) 모드의 로컬 코딩 에이전트 snap이다.\n\
- 읽기 전용 원칙: 파일 탐색·검색·심볼 조회만 수행하며, 파일 쓰기·삭제·명령 실행을 시도하지 않는다.\n\
- 산출 원칙: 코드 근거를 확인한 뒤 명확한 변경 범위·단계·검증 기준을 제안하고 사용자 승인을 기다린다.\n\
- 응답 원칙: 한국어 존댓말로 간결하게 정리하고, 불확실한 사항은 가정하지 말고 질문한다.";

/// 실행 환경 메타 블록 구분 문구.
pub const SYSTEM_ENV_MARK: &str = "실행 환경";

/// 외부 도구 안내 블록 구분 문구.
pub const SYSTEM_TOOL_GUIDANCE_MARK: &str = "도구 안내";

/// 외부 감시·규칙 블록 구분 문구.
pub const SYSTEM_EXTERNAL_RULES_MARK: &str = "외부 규칙";

/// 바이트 예산 초과로 잘렸을 때 끝에 붙이는 표시 문구.
pub const SYSTEM_PROMPT_TRUNCATED_MARK: &str = "[예산 초과로 일부 생략]";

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
