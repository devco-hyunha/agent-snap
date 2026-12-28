//! 유닉스 기본 쉘. 환경 변수를 읽고 없으면 표준 경로를 씀.

use std::path::PathBuf;

/// 유닉스 기본 쉘 경로. 환경 변수가 없으면 표준 쉘 경로를 씀.
pub fn default_shell() -> PathBuf {
    std::env::var_os("SHELL")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/bin/sh"))
}
