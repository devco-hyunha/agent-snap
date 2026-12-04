//! Windows 셸 스폰. Job Object를 셸보다 먼저 만들고 스폰 직후에 할당한다.
//! breakaway 확장 플래그는 걸지 않는다. 핸들 타입과 로직은 `job.rs`가 맡는다.

use std::path::Path;
use std::process::Command;
use std::process::Stdio;

use crate::consts::spawn::WINDOWS_SHELL_ARG;
use crate::consts::spawn::WINDOWS_SHELL_COMMAND;
use crate::tools::spawn::Tree;
use crate::tools::spawn::error::SpawnError;
use crate::tools::spawn::spawned::Spawned;

/// 명령 문자열을 작업 폴더에서 셸로 실행하고, Job Object 트리에 묶는다.
///
/// 실패는 자식을 시작하지 못했을 때만. 원인을 `SpawnError`로 밝힘.
pub(crate) fn spawn_command(command: &str, working_dir: &Path) -> Result<Spawned, SpawnError> {
    let job = Tree::create()?;
    let mut process = Command::new(WINDOWS_SHELL_COMMAND);
    process
        .arg(WINDOWS_SHELL_ARG)
        .arg(command)
        .current_dir(working_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let child = process.spawn().map_err(SpawnError::from_io)?;
    job.assign(&child)?;
    Ok(Spawned::new(child, job))
}
