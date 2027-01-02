//! Unix(Linux) 슬립 방지 구현. `systemd-inhibit ... cat` + `stdin` 파이프 EOF 해제.
//! `systemd` 미지원 환경(WSL·컨테이너·비-systemd 배포판)에서는 안전하게 no-op 폴백.

use std::path::Path;
use std::process::Child;
use std::process::Command;
use std::process::Stdio;

/// `systemd-inhibit` 자식 프로세스 핸들. `stdin` 닫힘 시 자동 종료되어 락이 해제됨.
pub(super) struct PlatformHandle {
    child: Child,
}

/// `/run/systemd/system` 존재와 `systemd-inhibit` 실행 가능 여부로 지원 판별.
pub(super) fn is_supported() -> bool {
    if !Path::new("/run/systemd/system").is_dir() {
        return false;
    }
    Command::new("systemd-inhibit")
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// `systemd-inhibit --what=idle --mode=block cat`을 띄워 절전을 억제. 실패 시 없음(no-op).
pub(super) fn acquire() -> Option<PlatformHandle> {
    if !is_supported() {
        return None;
    }
    let child = Command::new("systemd-inhibit")
        .args([
            "--what=idle",
            "--who=snap",
            "--why=Agent turn running",
            "--mode=block",
            "cat",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    Some(PlatformHandle { child })
}

/// `stdin` 파이프를 닫아 `cat`과 `systemd-inhibit`를 정상 종료시키고 회수.
pub(super) fn release(mut handle: PlatformHandle) {
    drop(handle.child.stdin.take());
    if matches!(handle.child.try_wait(), Ok(None)) {
        let _ = handle.child.kill();
    }
    let _ = handle.child.wait();
}
