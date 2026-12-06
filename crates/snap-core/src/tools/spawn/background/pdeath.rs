//! 유닉스 감시 시그널 한곳. 자식 맥락에 걸리는 `PR_SET_PDEATHSIG` 호출만 이 파일에 둠.
//!
//! 시그널은 자식을 만든 스레드가 끝날 때 발동.
//! 「만료 뒤 새로 시작하는 실행」(신규 백그라운드 스폰) 전용 경로.
#![allow(unsafe_code)]

/// 감시 시그널 번호. 부모 스레드가 끝나면 자식에게 보냄.
pub(crate) const PDEATH_SIGNAL: libc::c_int = libc::SIGKILL;

/// 자식 맥락에서 부를 시그널 설정. `pre_exec` 안에서는 할당 호출을 쓰지 않음.
/// 설정에 실패하면 자식을 시작하지 않는 편이 안전하므로 자식 프로세스를 끝냄.
pub(crate) fn pre_exec() -> impl Fn() -> Result<(), std::io::Error> + Send + Sync + Copy {
    || {
        let set = unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, PDEATH_SIGNAL, 0, 0, 0) };
        if set == -1 {
            std::process::exit(1);
        }
        Ok(())
    }
}
