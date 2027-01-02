//! 체크포인트 되돌리기 실행 경로(승인 통과 뒤에만 호출).
//! `code`(파일만)·`conversation`(대화만)·`both`(파일+대화) 3모드를 지원함.

use crate::consts::checkpoint::CHECKPOINT_TURN_KEY;
use crate::locale::checkpoint::CHECKPOINT_RESTORE_BOTH_DONE;
use crate::locale::checkpoint::CHECKPOINT_RESTORE_CONVERSATION_DONE;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::checkpoint::location::shadow_dir_for;
use crate::tools::checkpoint::mode::RestoreMode;
use crate::tools::checkpoint::shadow;
use crate::tools::failure;
use crate::tools::success;
use crate::tools::support::texts::checkpoint_restore_done;
use crate::tools::support::texts::checkpoint_restore_failed;

/// 직전 체크포인트로 작업 폴더를 되돌림(`code` 기본 모드).
pub fn restore_now(context: &ToolContext<'_>) -> ToolOutcome {
    restore_with_mode(context, RestoreMode::Code, None)
}

/// 지정 모드로 체크포인트를 되돌림.
/// `code`는 파일만, `conversation`은 파일 미변경+대화 지점 반환, `both`는 둘 다 수행함.
pub fn restore_with_mode(
    context: &ToolContext<'_>,
    mode: RestoreMode,
    requested_turn: Option<u64>,
) -> ToolOutcome {
    let target_turn = requested_turn.or_else(|| context.checkpoints.latest_turn_index());
    match mode {
        RestoreMode::Code => {
            if restore_files(context) {
                success(checkpoint_restore_done())
            } else {
                failure(checkpoint_restore_failed())
            }
        }
        RestoreMode::Conversation => success(with_turn_suffix(
            CHECKPOINT_RESTORE_CONVERSATION_DONE.as_str(),
            target_turn,
        )),
        RestoreMode::Both => {
            if restore_files(context) {
                success(with_turn_suffix(
                    CHECKPOINT_RESTORE_BOTH_DONE.as_str(),
                    target_turn,
                ))
            } else {
                failure(checkpoint_restore_failed())
            }
        }
    }
}

/// 그림자 저장소에서 작업 폴더 파일 상태를 되돌림.
fn restore_files(context: &ToolContext<'_>) -> bool {
    let store_dir = shadow_dir_for(context.config_dir, context.working_dir);
    shadow::restore(&store_dir, context.working_dir)
}

/// 대상 턴 인덱스가 있으면 결과 문자열 끝에 함께 표시함.
fn with_turn_suffix(base: &str, target_turn: Option<u64>) -> String {
    match target_turn {
        Some(turn) => format!("{base} ({CHECKPOINT_TURN_KEY}={turn})"),
        None => base.to_owned(),
    }
}
