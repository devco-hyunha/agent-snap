//! 유닉스 트리 종료 시험 명령. `sh` 기준 짧은 표준 명령만 둠.
//! `setsid`로 새 세션을 만든 자식은 그룹 시그널 범위 밖이다.

use crate::commands::MARKER_FILE;

/// 손자가 6초 뒤에 마커를 쓰고, 셸은 4초 동안 살아 있는 명령.
pub fn tree_command() -> String {
    format!("sh -c 'sleep 6 && echo leak > {MARKER_FILE}' & sleep 4")
}
