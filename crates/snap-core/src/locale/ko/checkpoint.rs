//! 한국어 체크포인트 문구. 되돌리기 승인 동작 단위와 도구 스키마 설명만 둠.

/// 되돌리기 승인 요청 동작 단위 문구. 체크포인트 되돌리기를 밝힘.
pub const CHECKPOINT_ACTION_RESTORE: &str = "체크포인트 되돌리기";

/// `checkpoint` 도구 설명. 되돌리기는 승인 규칙을 지난다고 함께 밝힘.
pub const CHECKPOINT_DESCRIPTION: &str = "파일 변화 전 상태 되돌리기. 승인 규칙을 지나야 실행됨";

/// `checkpoint` 도구 스키마의 `action` 칸 설명.
pub const CHECKPOINT_SCHEMA_ACTION: &str =
    "되돌리기는 restore. 파일 변화를 쓰기 전에 이전 상태를 그림자 저장소에 남김";

/// `checkpoint` 도구 스키마의 `mode` 칸 설명.
pub const CHECKPOINT_SCHEMA_MODE: &str =
    "복원 모드: code(파일만, 기본), conversation(대화만), both(파일+대화)";

/// `checkpoint` 도구 스키마의 `turn_index` 칸 설명.
pub const CHECKPOINT_SCHEMA_TURN: &str = "복원 대상 턴 인덱스(선택). 없으면 직전 기록 사용";

/// 체크포인트 되돌리기 성공 문구.
pub const CHECKPOINT_RESTORE_DONE: &str = "직전 체크포인트로 파일을 되돌렸습니다";

/// 체크포인트 대화 되돌리기 성공 문구.
pub const CHECKPOINT_RESTORE_CONVERSATION_DONE: &str =
    "대화 되돌리기 지점을 표시했습니다. 파일은 바꾸지 않았습니다";

/// 체크포인트 코드+대화 되돌리기 성공 문구.
pub const CHECKPOINT_RESTORE_BOTH_DONE: &str =
    "직전 체크포인트로 파일을 되돌리고 대화 되돌리기 지점을 표시했습니다";

/// 체크포인트 복원 모드 값 오류 문구.
pub const CHECKPOINT_MODE_INVALID: &str =
    "지원하지 않는 복원 모드입니다. code, conversation, both 중 하나를 쓰세요";

/// 체크포인트 되돌리기 실패 문구. 저장소·커밋 없음이나 되돌리기 실패를 밝힘.
pub const CHECKPOINT_RESTORE_FAILED: &str = "되돌릴 체크포인트가 없거나 되돌리지 못했습니다";
