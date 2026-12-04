//! 유닉스 프로세스 그룹 타입. 셸 pid를 그룹 id로 묶고 그룹 시그널을 한곳에서만 부른다.
//! 그룹 시그널은 셸이 자식으로 살아 pid를 보존하는 구간(기한 초과·중단)에서만 보낸다.
//! `libc::killpg` 날호출만 이 파일에 둔다.
#![allow(unsafe_code)]

use std::io::Error as IoError;
use std::process::Child;

use crate::tools::spawn::error::SpawnError;

/// 셸이 속한 프로세스 그룹. 그룹 id는 셸 pid와 같은 값.
pub(crate) struct ProcessGroup {
    /// 셸 프로세스 id. 그룹 id는 셸 id와 같은 값.
    pid: u32,
}

impl ProcessGroup {
    /// 스폰한 셸의 프로세스 그룹을 묶는다.
    pub(crate) fn new(child: &Child) -> Self {
        Self { pid: child.id() }
    }

    /// 그룹에 SIGKILL을 보낸다. 셸을 거둔 뒤에는 pid가 다른 프로세스에 재사용될 수 있어 드롭에서는 부르지 않는다.
    /// 그룹이 이미 비어 종료할 하위가 없는 상태(`ESRCH`)는 종료 성공. 그 밖의 실패는 원인을 그대로 돌려줌.
    pub(crate) fn kill(&self) -> Result<(), SpawnError> {
        let ok = unsafe { libc::killpg(self.pid as libc::pid_t, libc::SIGKILL) };
        if ok == -1 {
            let error = IoError::last_os_error();
            if error.raw_os_error() == Some(libc::ESRCH) {
                return Ok(());
            }
            return Err(SpawnError::from_io(error));
        }
        Ok(())
    }
}
