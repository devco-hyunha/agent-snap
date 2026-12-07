//! 체크포인트 되돌리기 실행 경로. 승인 통과 뒤에만 호출됨(결정 31).
//!
//! 전역 그림자 저장소의 직전 커밋 파일 상태를 "작업 폴더"에 되돌리고
//! 결과를 한 줄로 돌려줌. 저장소 자체가 작업 폴더 밖이라 프로젝트
//! `git` 저장소와 같은 폴더를 쓰지 않는다.

use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::checkpoint::location::shadow_dir_for;
use crate::tools::checkpoint::shadow;
use crate::tools::failure;
use crate::tools::success;
use crate::tools::support::texts::checkpoint_restore_done;
use crate::tools::support::texts::checkpoint_restore_failed;

/// 직전 체크포인트로 작업 폴더를 되돌림. 성공·실패를 도구 결과로 돌려줌.
pub fn restore_now(context: &ToolContext<'_>) -> ToolOutcome {
    let store_dir = shadow_dir_for(context.config_dir, context.working_dir);
    if shadow::restore(&store_dir, context.working_dir) {
        return success(checkpoint_restore_done());
    }
    failure(checkpoint_restore_failed())
}
