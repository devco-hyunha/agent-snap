//! Windows Job Object 핸들 타입. 핸들 소유·할당·종료·닫기를 한곳에 묶음.
//! 핸들을 닫는 곳은 이 파일의 드롭 한 곳뿐이다.
#![allow(unsafe_code)]

use std::io::Error as IoError;
use std::os::windows::raw::HANDLE;
use std::process::Child;

use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::System::JobObjects::AssignProcessToJobObject;
use windows_sys::Win32::System::JobObjects::CreateJobObjectW;
use windows_sys::Win32::System::JobObjects::JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
use windows_sys::Win32::System::JobObjects::JOBOBJECT_BASIC_LIMIT_INFORMATION;
use windows_sys::Win32::System::JobObjects::JOBOBJECT_EXTENDED_LIMIT_INFORMATION;
use windows_sys::Win32::System::JobObjects::JobObjectExtendedLimitInformation;
use windows_sys::Win32::System::JobObjects::SetInformationJobObject;
use windows_sys::Win32::System::JobObjects::TerminateJobObject;
use windows_sys::Win32::System::Threading::OpenProcess;
use windows_sys::Win32::System::Threading::PROCESS_SET_QUOTA;
use windows_sys::Win32::System::Threading::PROCESS_TERMINATE;

use crate::tools::spawn::error::SpawnError;

/// 닫을 때 트리 종료 플래그. breakaway 확장 플래그는 걸지 않는다.
const KILL_ON_CLOSE_FLAGS: u32 = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;

/// Job Object 핸들이 묶은 프로세스 트리.
pub(crate) struct Job {
    /// Job Object 핸들. 이 타입이 소유하고 드롭에서 닫는다.
    job: HANDLE,
}

impl Job {
    /// 셸보다 먼저 Job Object를 만든다. 닫을 때 종료 플래그만 건다.
    pub(crate) fn create() -> Result<Self, SpawnError> {
        let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if job.is_null() || job == INVALID_HANDLE_VALUE {
            return Err(SpawnError::from_io(IoError::last_os_error()));
        }
        let tree = Self { job };
        if let Err(error) = tree.set_kill_on_close() {
            tree.close();
            return Err(error);
        }
        Ok(tree)
    }

    /// 스폰한 셸을 Job Object에 할당한다. 할당은 이미 있는 하위에 소급 적용되지 않는다.
    ///
    /// 셸 핸들은 할당에 필요한 권한으로만 열어 닫는다.
    pub(crate) fn assign(&self, child: &Child) -> Result<(), SpawnError> {
        let flags = PROCESS_SET_QUOTA | PROCESS_TERMINATE;
        let process = unsafe { OpenProcess(flags, 0, child.id()) };
        if process.is_null() || process == INVALID_HANDLE_VALUE {
            return Err(SpawnError::from_io(IoError::last_os_error()));
        }
        let ok = unsafe { AssignProcessToJobObject(self.job, process) };
        unsafe { CloseHandle(process) };
        if ok == 0 {
            return Err(SpawnError::from_io(IoError::last_os_error()));
        }
        Ok(())
    }

    /// 트리를 강제로 끝낸다. 드롭의 핸들 닫기와 같은 종료 결과.
    /// 종료 호출이 실패하면 원인을 그대로 돌려줌.
    pub(crate) fn kill(&self) -> Result<(), SpawnError> {
        let ok = unsafe { TerminateJobObject(self.job, 0) };
        if ok == 0 {
            return Err(SpawnError::from_io(IoError::last_os_error()));
        }
        Ok(())
    }

    /// 닫을 때 종료 플래그만 설정한다.
    fn set_kill_on_close(&self) -> Result<(), SpawnError> {
        let limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION {
            BasicLimitInformation: JOBOBJECT_BASIC_LIMIT_INFORMATION {
                LimitFlags: KILL_ON_CLOSE_FLAGS,
                ..Default::default()
            },
            ..Default::default()
        };
        let ok = unsafe {
            SetInformationJobObject(
                self.job,
                JobObjectExtendedLimitInformation,
                std::ptr::from_ref(&limits).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if ok == 0 {
            return Err(SpawnError::from_io(IoError::last_os_error()));
        }
        Ok(())
    }

    /// 핸들 닫기. 닫히면 묶인 트리가 함께 끝난다.
    fn close(&self) {
        unsafe { CloseHandle(self.job) };
    }
}

impl Drop for Job {
    /// 핸들을 닫는다. 닫히면 묶인 트리가 함께 끝난다.
    fn drop(&mut self) {
        self.close();
    }
}
