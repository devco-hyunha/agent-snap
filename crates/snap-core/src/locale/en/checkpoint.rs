//! 영어 체크포인트 문구. 되돌리기 승인 동작 단위와 도구 스키마 설명만 둠.

/// 되돌리기 승인 요청 동작 단위 문구. 체크포인트 되돌리기를 밝힘.
pub const CHECKPOINT_ACTION_RESTORE: &str = "checkpoint restore";

/// `checkpoint` 도구 설명. 되돌리기는 승인 규칙을 지난다고 함께 밝힘.
pub const CHECKPOINT_DESCRIPTION: &str =
    "Restore files to a previous state. Runs only after the approval rules pass";

/// `checkpoint` 도구 스키마의 `action` 칸 설명.
pub const CHECKPOINT_SCHEMA_ACTION: &str =
    "restore for undo. Previous state is recorded in the shadow repository before a write";

/// 체크포인트 되돌리기 성공 문구.
pub const CHECKPOINT_RESTORE_DONE: &str = "Restored files to the previous checkpoint";

/// 체크포인트 되돌리기 실패 문구. 저장소·커밋 없음이나 되돌리기 실패를 밝힘.
pub const CHECKPOINT_RESTORE_FAILED: &str = "No checkpoint to restore, or the restore failed";
