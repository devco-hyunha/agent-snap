//! 유닉스 감시 스레드 한곳. 자식을 끝까지 기다리는 스레드를 자식마다 하나 붙임.
//!
//! 스레드가 기다림을 끝내면 스레드가 끝나고, 스레드가 끝나면 자식에 시그널이 발동.
#![allow(unsafe_code)]

use std::process::Child;

/// 자식 수명 감시 스레 묶음. 스레드 붙이기만 맡고 상태는 담지 않음.
pub(crate) struct Watcher;

impl Watcher {
    /// 자식을 기다리는 전용 스레드를 하나 붙임. 스레드는 자식이 끝날 때까지 살음.
    ///
    /// 스레드는 자식을 빌려 오지 않고 소유권만 받아 기다림. 자식이 먼저 끝나면
    /// 스레드가 끝났으므로 그 시점에 시그널이 발동.
    /// 붙이기에 실패할 수 있는 경로가 없어 돌려주는 값이 없음.
    pub(crate) fn attach(child: Child) {
        let mut child = child;
        std::thread::Builder::new()
            .name("snap-bg-watcher".to_owned())
            .stack_size(WATCHER_STACK_BYTES)
            .spawn(move || {
                let _ = child.wait();
            })
            .ok();
    }
}

/// 감시 스레드 스택 바이트. 재귀 없는 대기 하나만 맡아 기본보다 좁게 둠.
const WATCHER_STACK_BYTES: usize = 64 * 1024;
