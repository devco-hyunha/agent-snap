//! 프로세스 트리 종료 시험 재료. 기한 설정·크레이트 소스 경로만 둠.
//! 폴더·설정·컨텍스트 재료는 `../common/materials.rs`를 재수출.

use std::path::Path;
use std::path::PathBuf;

use snap_core::config::Config;
use snap_core::config::config_from_str;

pub use crate::shared::Workspace;
pub use crate::shared::context_of;
pub use crate::shared::context_of_with_cancel;

// `config`은 Windows 드롭 시험만 쓴다. 유닉스 쪽은 범위 밖 표시라 기한 설정만 쓴다.
#[cfg(windows)]
pub use crate::shared::config;

#[allow(clippy::expect_used)]
/// 실행 기한을 초로 정한 시험용 설정.
pub fn config_with_deadline(seconds: u64) -> Config {
    let text = format!("{{\"agent\": {{\"run_command_deadline\": {seconds}}}}}");
    config_from_str(&text, Path::new("snap.jsonc")).expect("test config parses")
}

/// 크레이트 소스 폴더. 구조·플래그 확인이 여는 파일 자리.
pub fn src_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")
}
