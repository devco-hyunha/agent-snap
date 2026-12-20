//! 교정 동작 모드 이름 규칙. 설정 검증과 설정 값 읽기가 같은 목록을 씀.
//! 모드 열거형 자체는 `mode.rs`에 있음. 기본값 이름 상수는 `consts/monitor.rs`가 정본.

use crate::consts::monitor::MONITOR_MODE_DEFAULT;
use crate::monitor::correct::mode::CorrectionMode;

/// 설정에 적는 모드 이름 3종. 이 목록 밖은 모르는 값으로 거부함.
pub const MODE_NAMES: [&str; 3] = [MONITOR_MODE_DEFAULT, "detect-and-correct", "off"];

/// 모드 이름이 허용 목록 안에 있는지 확인.
#[must_use]
pub fn is_mode_name(name: &str) -> bool {
    MODE_NAMES.contains(&name)
}

/// 설정 이름에서 모드로 바꿈. 기본값 이름은 상수 정본과 비교하고, 목록 밖은 기본 모드(감지만).
#[must_use]
pub fn mode_of_setting(name: &str) -> CorrectionMode {
    match name {
        MONITOR_MODE_DEFAULT => CorrectionMode::DetectOnly,
        "detect-and-correct" => CorrectionMode::DetectAndCorrect,
        "off" => CorrectionMode::Off,
        _ => CorrectionMode::DetectOnly,
    }
}
