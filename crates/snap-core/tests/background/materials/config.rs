//! 점검 경로 시험용 설정 재료. 점검 간격·실행 기한 설정만 만듦.

use std::path::Path;

use snap_core::config::Config;
use snap_core::config::config_from_str;

/// 점검 간격을 초로 정한 시험용 설정.
#[allow(clippy::expect_used)]
pub fn config_with_wake_interval(seconds: u64) -> Config {
    let text = format!("{{\"agent\": {{\"wake_interval_seconds\": {seconds}}}}}");
    config_from_str(&text, Path::new("snap.jsonc")).expect("test config parses")
}

/// 전 구간 시험용 설정. 실행 기한(만료 전환용)과 점검 간격을 함께 정함.
#[allow(clippy::expect_used)]
pub fn config_for_full_cycle(run_deadline: u64, wake_interval: u64) -> Config {
    let text = format!(
        "{{\"agent\": {{\"run_command_deadline\": {run_deadline}, \"wake_interval_seconds\": {wake_interval}}}}}"
    );
    config_from_str(&text, Path::new("snap.jsonc")).expect("test config parses")
}
