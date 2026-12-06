//! 점검용 세션 재확인. 자식의 종료 여부와 파이프 출력을 한 번만 읽음.
//! 판독 타입은 `reading`, 판정(종료 완결·미종료 갱신)은 `check`가 맡고, 이 파일은 읽기만 맡음.

use std::io::Read;
use std::process::Child;
use std::process::ChildStderr;
use std::process::ChildStdout;

use crate::tools::background::reading::SessionReading;
use crate::tools::spawn::Spawned;

/// 재확인 대상 세션의 파이프 묶음. 등록 때 뗀 파이프를 점검마다 함께 읽음.
pub(crate) struct ProbeSession {
    /// 자식 프로세스. 감시 스레드가 가져간 묶음은 없음.
    pub child: Option<Child>,

    /// 표준 출력 파이프. 트리가 끝나면 읽기가 풀림.
    pub stdout: Option<ChildStdout>,

    /// 표준 오류 파이프.
    pub stderr: Option<ChildStderr>,
}

impl ProbeSession {
    /// 세션에서 파이프와 자식을 떼어 재확인 묶음을 만듦. 감시 스레드가 가져간 묶음은 빈 파이프.
    pub(crate) fn take(spawned: &mut Spawned) -> Self {
        let mut child = spawned.child.take();
        let mut stdout = None;
        let mut stderr = None;
        if let Some(current) = child.as_mut() {
            stdout = current.stdout.take();
            stderr = current.stderr.take();
        }
        Self {
            child,
            stdout,
            stderr,
        }
    }

    /// 재확인 끝난 파이프와 자식을 세션으로 되돌림. 목록 보유 수명은 그대로 둠.
    pub(crate) fn put_back(self, spawned: &mut Spawned) {
        spawned.child = self.child;
    }
}

/// 세션을 한 번 재확인해 종료 여부와 출력을 읽음. 표준 출력·오류는 따로 읽고 한 판독으로 묶음.
pub(crate) fn read_session(session: &mut ProbeSession) -> SessionReading {
    let exit_code = session
        .child
        .as_mut()
        .and_then(|child| child.try_wait().ok().flatten())
        .and_then(|status| status.code());
    SessionReading {
        exit_code,
        stdout: read_pipe(&mut session.stdout),
        stderr: read_pipe(&mut session.stderr),
    }
}

/// 파이프를 끝까지 읽어 UTF-8 본문으로 만듦. 없거나 읽기 실패는 빈 본문.
fn read_pipe<S>(stream: &mut Option<S>) -> String
where
    S: Read,
{
    let Some(stream) = stream.as_mut() else {
        return String::new();
    };
    let mut bytes = Vec::new();
    if stream.read_to_end(&mut bytes).is_err() {
        return String::new();
    }
    String::from_utf8_lossy(&bytes).into_owned()
}
