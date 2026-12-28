//! 셸 스폰 결과 대기 로직. 기한까지 자식을 기다리고 파이프 리더 결과를 합침.
//! 파이프 읽기·상한 버퍼 관리는 `pipe`가 맡음.

use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;
use std::time::Instant;

use tokio_util::sync::CancellationToken;

use crate::consts::spawn::SPAWN_POLL_INTERVAL_MILLIS;
use crate::tools::spawn::Spawned;
use crate::tools::spawn::error::SpawnError;
use crate::tools::spawn::pipe::snapshot_buffer;
use crate::tools::spawn::pipe::spawn_pipe_reader;
use crate::tools::spawn::report::PipedStreams;
use crate::tools::spawn::report::RunReport;
use crate::tools::spawn::report::WaitOutcome;

/// 자식을 기한까지 기다리고 합친 출력을 읽음.
/// 기한을 넘기면 자식을 살려 두고 스레드 합류 없이 현재까지 모인 출력만 돌려줌(데드락 방지).
pub(crate) fn collect_output(
    mut spawned: Spawned,
    streams: PipedStreams,
    deadline: Duration,
    cancel: &CancellationToken,
) -> Result<RunReport, SpawnError> {
    let started = Instant::now();
    let PipedStreams { stdout, stderr } = streams;
    let stdout_buf = Arc::new(Mutex::new(Vec::new()));
    let stderr_buf = Arc::new(Mutex::new(Vec::new()));
    let stdout_thread = spawn_pipe_reader(stdout, Arc::clone(&stdout_buf));
    let stderr_thread = spawn_pipe_reader(stderr, Arc::clone(&stderr_buf));
    let outcome = wait_until_exit(&mut spawned, started, deadline, cancel);
    let kept = matches!(outcome, Ok(WaitOutcome::Expired));
    if matches!(outcome, Ok(WaitOutcome::Done | WaitOutcome::Cancelled)) {
        let _ = stdout_thread.join();
        let _ = stderr_thread.join();
    }
    let stdout_text = snapshot_buffer(&stdout_buf);
    let stderr_text = snapshot_buffer(&stderr_buf);
    let exit_code = spawned
        .child
        .as_mut()
        .and_then(|child| child.try_wait().ok().flatten())
        .and_then(|status| status.code());
    let outcome = outcome?;
    Ok(RunReport {
        output: format!("{stdout_text}{stderr_text}"),
        exit_code,
        has_expired: kept,
        is_cancelled: outcome == WaitOutcome::Cancelled,
        spawned: kept.then_some(spawned),
    })
}

/// 기한까지 자식이 끝났는지 기다림. 기한 초과는 살려 두고, 취소이면 트리를 끝내고 결과를 돌려줌.
fn wait_until_exit(
    spawned: &mut Spawned,
    started: Instant,
    deadline: Duration,
    cancel: &CancellationToken,
) -> Result<WaitOutcome, SpawnError> {
    let poll = Duration::from_millis(SPAWN_POLL_INTERVAL_MILLIS);
    loop {
        if cancel.is_cancelled() {
            spawned.kill_tree()?;
            return Ok(WaitOutcome::Cancelled);
        }
        let Some(child) = spawned.child.as_mut() else {
            if started.elapsed() >= deadline {
                return Ok(WaitOutcome::Expired);
            }
            std::thread::sleep(poll);
            continue;
        };
        match child.try_wait() {
            Ok(Some(_)) => return Ok(WaitOutcome::Done),
            Ok(None) if started.elapsed() >= deadline => return Ok(WaitOutcome::Expired),
            Ok(None) => std::thread::sleep(poll),
            Err(_) => return Ok(WaitOutcome::Done),
        }
    }
}
