//! 턴용 재시도 래퍼 조립. 자동 모드면 재요청 감싼기를 감싸고 재시도 설정을 붙임.

use std::sync::Arc;

use snap_core::config::Config;
use snap_core::llm::HttpTransport;
use snap_core::llm::RetryClient;
use snap_core::llm::SystemRandomSource;
use snap_core::monitor::BreakFlagHandle;
use snap_core::monitor::CorrectionMode;
use snap_core::monitor::LimitExceededFlag;

use super::super::wiring_pass::correction_pass;

/// 모드에 맞는 재요청 감싼기로 재시도 래퍼 클라이언트를 만듦. 자동 모드만 감싼기를 감쌈.
/// 재시도 설정은 HTTP 설정 정본에서 읽고 한 겹만 씌움.
#[must_use]
pub fn retry_client(
    config: &Config,
    transport: HttpTransport,
    break_flag: BreakFlagHandle,
    limit: Arc<LimitExceededFlag>,
) -> RetryClient<super::super::wiring_pass::CorrectionPass, SystemRandomSource> {
    // 자동 교정 판정 정본: 감시가 실제로 도는지(`monitoring_active`)에 모드를 함께 본다. 델타·스텝 경로와 같은 기준.
    let correcting = config.monitor.monitoring_active()
        && CorrectionMode::DetectAndCorrect == config.monitor.mode;
    let pass = correction_pass(
        correcting,
        transport,
        break_flag,
        limit,
        config.monitor.strategy.clone(),
    );
    let retry_settings = snap_core::llm::retry_settings_of(&config.http);
    let rng = SystemRandomSource::default();
    RetryClient::new(pass, retry_settings, rng)
}
