//! OS별 슬립 방지 모듈 선언과 활성 턴 참조 카운트 가드.

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
use unix as platform;
#[cfg(windows)]
use windows as platform;

use std::sync::Mutex;
use std::sync::OnceLock;

/// 활성 턴 참조 카운트와 플랫폼 슬립 억제 핸들을 보관.
struct SleepState {
    active_count: usize,
    handle: Option<platform::PlatformHandle>,
}

static SLEEP_STATE: OnceLock<Mutex<SleepState>> = OnceLock::new();

fn shared_state() -> &'static Mutex<SleepState> {
    SLEEP_STATE.get_or_init(|| {
        Mutex::new(SleepState {
            active_count: 0,
            handle: None,
        })
    })
}

/// 현재 OS 환경이 슬립 방지를 지원하는지 반환.
#[must_use]
pub fn is_sleep_prevent_supported() -> bool {
    platform::is_supported()
}

/// 활성 턴 동안 OS 슬립을 억제하는 RAII 가드. 드롭 시 참조가 0이면 자동 해제.
pub struct SleepGuard {
    active: bool,
}

impl SleepGuard {
    /// 슬립 방지 설정이 켜져 있을 때만 억제를 획득. 꺼져 있으면 빈 가드 반환.
    #[must_use]
    pub fn acquire(enabled: bool) -> Self {
        if !enabled {
            return Self { active: false };
        }
        if let Ok(mut state) = shared_state().lock() {
            state.active_count += 1;
            if state.active_count == 1 {
                state.handle = platform::acquire();
            }
        }
        Self { active: true }
    }
}

impl Drop for SleepGuard {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        if let Ok(mut state) = shared_state().lock() {
            state.active_count = state.active_count.saturating_sub(1);
            if state.active_count == 0
                && let Some(handle) = state.handle.take()
            {
                platform::release(handle);
            }
        }
    }
}
