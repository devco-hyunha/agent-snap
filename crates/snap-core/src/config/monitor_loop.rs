//! 감시 설정에서 교정 루프를 만드는 조립. 모드·상한을 루프로 옮김.
//! 설정 타입 자체는 `types.rs`가 담고, 기본값은 `config::defaults`가 정함.

use crate::config::monitor_types::types::MonitorSettings;
use crate::monitor::CorrectionLoop;

/// 설정에서 교정 루프 조립. 모드·상한을 루프로 옮김(상한은 설정 값 그대로).
#[must_use]
pub fn correction_loop(settings: &MonitorSettings) -> CorrectionLoop {
    CorrectionLoop::with_limit(settings.mode, settings.correction_max_attempts)
}
