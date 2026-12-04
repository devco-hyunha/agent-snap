//! 유닉스 셸 스폰. 셸을 새 프로세스 그룹으로 세운다.
//! 그룹 타입과 시그널 로직은 `group.rs`가 맡는다.

use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::process::Stdio;

use crate::consts::spawn::UNIX_SHELL_ARG;
use crate::consts::spawn::UNIX_SHELL_COMMAND;
use crate::tools::spawn::Tree;
use crate::tools::spawn::error::SpawnError;
use crate::tools::spawn::spawned::Spawned;

/// 명령 문자열을 작업 폴더에서 셸로 실행하고, 새 프로세스 그룹으로 세운다.
///
/// 실패는 자식을 시작하지 못했을 때만. 원인을 `SpawnError`로 밝힘.
pub(crate) fn spawn_command(command: &str, working_dir: &Path) -> Result<Spawned, SpawnError> {
    let mut process = Command::new(UNIX_SHELL_COMMAND);
    process
        .arg(UNIX_SHELL_ARG)
        .arg(command)
        .current_dir(working_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    let child = process.spawn().map_err(SpawnError::from_io)?;
    let group = Tree::new(&child);
    Ok(Spawned::new(child, group))
}
