//! Windows 셸 스폰. `cmd.exe /C`로 명령 문자열을 작업 폴더에서 실행함.
//! 표준 입력은 닫고, 표준 출력·표준 오류는 pipe로 받아 합쳐 읽음.

use std::path::Path;
use std::process::Child;
use std::process::Command;
use std::process::Stdio;

use crate::consts::spawn::WINDOWS_SHELL_ARG;
use crate::consts::spawn::WINDOWS_SHELL_COMMAND;
use crate::tools::spawn::error::SpawnError;

/// 명령 문자열을 작업 폴더에서 실행함.
///
/// 실패는 자식을 시작하지 못했을 때만. 원인을 `SpawnError`로 밝힘.
pub fn spawn_command(command: &str, working_dir: &Path) -> Result<Child, SpawnError> {
    let mut process = Command::new(WINDOWS_SHELL_COMMAND);
    process
        .arg(WINDOWS_SHELL_ARG)
        .arg(command)
        .current_dir(working_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    process.spawn().map_err(SpawnError::from_io)
}
