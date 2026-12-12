//! 도구 골격 설정·폴더 재료. 설정 값과 시험용 임시 폴더 경로만 둠.
//! 가짜 도구 정의는 `fake_tool`, 승인자 정의는 `static_approver`가 담당.

use std::path::Path;
use std::path::PathBuf;

use snap_core::config::Config;
use snap_core::config::config_from_str;

/// 시험용 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
pub fn config() -> Config {
    config_from_str("{}", Path::new("test-snap.jsonc")).expect("test config parses")
}

/// 시험용 작업 폴더. 저장소 루트 기준 임시 폴더 경로.
pub fn test_dir() -> PathBuf {
    std::env::temp_dir().join("snap-tools-test")
}

/// 시험용 사용자 설정 폴더. 작업 폴더와 같은 부모 아래에 두는 경로.
pub fn test_config_dir() -> PathBuf {
    test_dir()
        .parent()
        .map(|parent| parent.join("snap-tools-config-test"))
        .unwrap_or_else(|| std::env::temp_dir().join("snap-tools-config-test"))
}
