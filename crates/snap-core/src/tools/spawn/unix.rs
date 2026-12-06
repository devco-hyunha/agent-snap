//! 유닉스 셸 스폰. 셸을 새 프로세스 그룹으로 세움.
//! 그룹 타입과 시그널 로직은 `group.rs`가 맡음.
#![allow(unsafe_code)] // `pre_exec` 감싼 `unsafe` 블록 한 곳만 연다(시그널 파일에 이어지는 재수출 경로).

use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::process::Stdio;

use crate::consts::spawn::UNIX_SHELL_ARG;
use crate::consts::spawn::UNIX_SHELL_COMMAND;
use crate::tools::spawn::Tree;
use crate::tools::spawn::background::pre_exec;
use crate::tools::spawn::background::watcher::Watcher;
use crate::tools::spawn::error::SpawnError;
use crate::tools::spawn::spawned::Spawned;

/// 명령 문자열을 작업 폴더에서 셸로 실행하고, 새 프로세스 그룹으로 세움.
///
/// 실패는 자식을 시작하지 못했을 때만. 원인을 `SpawnError`로 밝힘.
pub(crate) fn spawn_command(command: &str, working_dir: &Path) -> Result<Spawned, SpawnError> {
    let mut process = shell_command(command, working_dir);
    let child = process.spawn().map_err(SpawnError::from_io)?;
    let group = Tree::new(&child);
    Ok(Spawned::new(child, group))
}

/// 백그라운드로 살려 두는 자식 스폰. 부모 종료 시 감시 시그널이 자식을 함께 끝냄.
///
/// 감시 스레드 하나가 자식 수명을 맡고, 자식이 끝날 때까지 살아 있음.
/// 자식은 감시 스레드가 소유권으로 가져가므로 이 묶음에는 트리에 필요한 식별만 남김.
/// 「만료 뒤에 새로 시작하는 실행」 전용 경로. 지금은 호출부가 없음.
#[allow(dead_code)]
pub(crate) fn spawn_background(command: &str, working_dir: &Path) -> Result<Spawned, SpawnError> {
    let mut process = shell_command(command, working_dir);
    // 자식 맥락에 시그널을 거는 호출이라 `unsafe` 블록으로 감쌈.
    unsafe {
        process.pre_exec(pre_exec());
    }
    let child = process.spawn().map_err(SpawnError::from_io)?;
    let group = Tree::new(&child);
    Watcher::attach(child);
    Ok(Spawned::new_childless(group))
}

/// 공통 셸 명령 조립. 그룹 세움·pipe·입력 닫기는 두 경로가 함께 씀.
fn shell_command(command: &str, working_dir: &Path) -> Command {
    let mut process = Command::new(UNIX_SHELL_COMMAND);
    process
        .arg(UNIX_SHELL_ARG)
        .arg(command)
        .current_dir(working_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    process
}
