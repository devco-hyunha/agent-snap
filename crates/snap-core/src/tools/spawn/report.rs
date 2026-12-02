//! 셸 스폰 결과 타입. 합친 출력·종료 코드·기한 초과 보고서와 자식 pipe 묶음.
//! 읽기·대기 로직은 `spawn::wait`가 맡음.

use std::process::Child;
use std::process::ChildStderr;
use std::process::ChildStdout;

/// 자식의 출력 pipe 두 개. 자식이 끝나거나 `kill`하면 읽기가 풀림.
pub struct PipedStreams {
    /// 표준 출력 pipe.
    pub stdout: Option<ChildStdout>,

    /// 표준 오류 pipe.
    pub stderr: Option<ChildStderr>,
}

impl PipedStreams {
    /// 자식에서 출력 pipe를 떼어옴.
    pub fn take(child: &mut Child) -> Self {
        Self {
            stdout: child.stdout.take(),
            stderr: child.stderr.take(),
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
}
