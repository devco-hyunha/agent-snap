//! 감시 설정 모드 어댑터. 설정 문자열을 모드로 바꾸는 로직만 담음.

use serde::Deserialize;

use crate::monitor::CorrectionMode;
use crate::monitor::mode_of_setting;

/// 설정 이름에서 교정 동작 모드로 바꿈. 빈 값(생략)은 기본 모드(감지만).
/// 목록 밖 값은 거부 검증이 먼저 걸러 냄.
pub(super) fn mode_from_name<'de, D>(deserializer: D) -> Result<CorrectionMode, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let name = String::deserialize(deserializer)?;
    Ok(mode_of_setting(&name))
}
