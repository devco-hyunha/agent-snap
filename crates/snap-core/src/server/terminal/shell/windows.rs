//! 윈도우 기본 쉘. PowerShell을 씀.

use std::path::PathBuf;

/// 윈도우 기본 쉘 경로.
pub fn default_shell() -> PathBuf {
    PathBuf::from("powershell")
}
