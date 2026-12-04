//! 셸 스폰 결과 타입. 합친 출력·종료 코드·기한 초과 보고서와 자식 pipe 묶음.
//! 읽기·대기 로직은 `spawn::wait`가 맡음.

use std::process::ChildStderr;
use std::process::ChildStdout;

use crate::tools::spawn::Spawned;

/// 자식의 출력 pipe 두 개. 트리가 끝나면 읽기가 풀림.
pub struct PipedStreams {
    /// 표준 출력 pipe.
    pub stdout: Option<ChildStdout>,

    /// 표준 오류 pipe.
    pub stderr: Option<ChildStderr>,
}

impl PipedStreams {
    /// 스폰 결과 묶음에서 출력 pipe를 떼어옴.
    pub fn take(spawned: &mut Spawned) -> Self {
        Self {
            stdout: spawned.child.stdout.take(),
            stderr: spawned.child.stderr.take(),
        }
    }
}

/// 셸 스폰 결과 보고서. 합친 출력·종료 코드·기한 초과.
pub struct RunReport {
    /// 표준 출력과 표준 오류를 합친 본문.
    pub output: String,

    /// 종료 코드. 프로세스가 나간 코드.
    pub exit_code: Option<i32>,

    /// 실행 기한을 넘겼는지.
    pub has_expired: bool,

    /// 명령 중단(루프 취소)으로 트리를 끝냈는지.
    pub is_cancelled: bool,
}

/// 대기 결과. 종료·기한 초과·중단.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum WaitOutcome {
    /// 자식이 기한 안에 끝남.
    Done,

    /// 기한을 넘김.
    Expired,

    /// 루프 취소를 받음.
    Cancelled,
}
