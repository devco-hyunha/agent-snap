//! 체크포인트 상수. 저장 위치·보존 상수·되돌리기 동작 이름만 둠.

/// 체크포인트 저장 폴더 이름. 전역 저장소(`~/.local/share/snap`) 아래에 만든다.
///
/// 저장 위치는 작업 폴더 밖 전역 경로다(주류 관행: Claude Code `~/.claude/file-history/`,
/// Gemini CLI `~/.gemini/history/`). 프로젝트 저장소가 있는 폴더에서 인덱스·브랜치를
/// 함께 움직이지 않으려 작업 폴더와 별다른 폴더에 둔다.
pub const CHECKPOINT_STORE_DIR_NAME: &str = "checkpoints";

/// 프로젝트별 그림자 저장소 폴더 이름 접두어. 뒤에는 경로 해시가 온다.
pub const CHECKPOINT_PROJECT_DIR_PREFIX: &str = "project-";

/// 그림자 저장소의 커밋을 가리키는 고정 가지 이름.
/// 매 기록마다 이 가지를 새 커밋으로 옮기고, 되돌리기는 직전 가리킴을 쓴다.
pub const CHECKPOINT_REF_NAME: &str = "refs/snap/checkpoint";

/// 그림자 저장소 커밋 작성자 이름. 저장소 설정에 의존하지 않고 명령 인자로 고정한다.
pub const CHECKPOINT_COMMIT_NAME: &str = "snap";

/// 그림자 저장소 커밋 작성자 주소. 저장소 설정에 의존하지 않고 명령 인자로 고정한다.
pub const CHECKPOINT_COMMIT_EMAIL: &str = "snap@local";

/// 체크포인트 보존 개수 상한. 넘기면 오래된 커밋부터 버린다(무제한 보존 금지).
pub const CHECKPOINT_KEEP_LIMIT: usize = 100;

/// `checkpoint` 도구 인자 동작 키. `restore`일 때만 되돌리기를 실행함.
pub const CHECKPOINT_ACTION_RESTORE: &str = "restore";
