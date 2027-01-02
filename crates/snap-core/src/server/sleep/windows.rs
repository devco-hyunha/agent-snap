//! Windows 슬립 방지 구현. 전용 OS 스레드 1개에서 `SetThreadExecutionState` 호출.
//! 프로세스 종료 시 커널이 실행 상태를 자동 해제함.
#![allow(unsafe_code)]

use std::sync::mpsc;
use std::sync::mpsc::Sender;
use std::thread;

use windows_sys::Win32::System::Power::ES_CONTINUOUS;
use windows_sys::Win32::System::Power::ES_SYSTEM_REQUIRED;
use windows_sys::Win32::System::Power::SetThreadExecutionState;

/// 전용 스레드에 전달하는 해제 신호 핸들.
pub(super) struct PlatformHandle {
    tx: Sender<()>,
}

/// Windows 환경은 `SetThreadExecutionState`를 항상 지원.
pub(super) fn is_supported() -> bool {
    true
}

/// 전용 OS 스레드를 띄워 시스템 절전을 억제하고 해제 채널을 반환.
pub(super) fn acquire() -> Option<PlatformHandle> {
    let (tx, rx) = mpsc::channel::<()>();
    thread::Builder::new()
        .name("snap-sleep-guard".to_owned())
        .spawn(move || {
            // SAFETY: Win32 `SetThreadExecutionState`는 호출 스레드에 바인딩된 플래그 설정 API.
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED);
            }
            let _ = rx.recv();
            // SAFETY: 스레드 종료 전 명시적으로 절전 억제를 해제.
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS);
            }
        })
        .ok()?;
    Some(PlatformHandle { tx })
}

/// 해제 신호를 보내 전용 스레드가 억제를 풀고 종료하게 함.
pub(super) fn release(handle: PlatformHandle) {
    let _ = handle.tx.send(());
}
