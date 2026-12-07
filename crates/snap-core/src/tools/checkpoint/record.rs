//! 쓰기 도구가 파일을 바꾸기 전에 이전 상태를 체크포인트로 기록하는 경로.
//!
//! 기록은 승인 통과 뒤에만 실행됨(승인 거부 시 커밋 미등록, 결정 31).
//! 그림자 저장소는 "작업 폴더 밖" 전역 경로(사용자 홈 아래, 주류 관행)에 만들고,
//! 저장 위치 계산은 `location` 한곳 정본이 맡는다. 프로젝트 저장소 폴더에는
//! 아무것도 쓰지 않으므로 프로젝트 `git`의 인덱스·`HEAD`는 건드리지 않는다.

use crate::tools::ToolContext;
use crate::tools::checkpoint::location::shadow_dir_for;
use crate::tools::checkpoint::shadow;

/// 쓰기 도구가 파일을 바꾸기 전에 이전 상태 커밋을 하나 기록함.
///
/// 성공하면 컨텍스트 체크포인트 목록에 커밋 식별자를 남기고 참을 돌려줌.
/// 그림자 저장소 작업이 실패하면 기록하지 않음(도구 실행은 막지 않음).
pub fn record_before_write(context: &ToolContext<'_>, message: &str) -> bool {
    let store_dir = shadow_dir_for(context.config_dir, context.working_dir);
    let Some(commit) = shadow::snapshot(&store_dir, context.working_dir, message) else {
        return false;
    };
    context.checkpoints.record(commit);
    true
}
