//! 셸 스폰 결과 읽기·대기 로직. pipe를 끝까지 읽고 기한까지 자식을 기다림.
//!
//! 읽기는 pipe가 닫힐 때 끝남. 기한 초과·중단으로 트리를 끝내 pipe를 닫음 → 읽기 스레드가 풀림.

use std::io::Read;
use std::time::Duration;
use std::time::Instant;

use tokio_util::sync::CancellationToken;

use crate::consts::spawn::SPAWN_POLL_INTERVAL_MILLIS;
use crate::tools::spawn::Spawned;
use crate::tools::spawn::error::SpawnError;
use crate::tools::spawn::report::PipedStreams;
use crate::tools::spawn::report::RunReport;
use crate::tools::spawn::report::WaitOutcome;

/// 자식을 기한까지 기다리고 합친 출력을 읽음.
///
/// 기한을 넘기거나 취소되면 트리를 끝내고 읽은 만큼만 남김. 트리는 이 함수가 다 끝날 때 드롭으로 닫힘.
pub(crate) fn collect_output(
    mut spawned: Spawned,
    streams: PipedStreams,
    deadline: Duration,
    cancel: &CancellationToken,
) -> Result<RunReport, SpawnError> {
    let started = Instant::now();
    let PipedStreams { stdout, stderr } = streams;
    let stdout_thread = std::thread::spawn(move || read_pipe(stdout));
    let stderr_thread = std::thread::spawn(move || read_pipe(stderr));
    let outcome = wait_until_exit(&mut spawned, started, deadline, cancel);
    let stdout_text = join_reader(stdout_thread);
    let stderr_text = join_reader(stderr_thread);
    let exit_code = spawned.child.wait().ok().and_then(|status| status.code());
    drop(spawned);
    // 읽기 스레드를 먼저 합류시킨 뒤 종료 실패를 돌려줌.
    let outcome = outcome?;
    Ok(RunReport {
        output: format!("{stdout_text}{stderr_text}"),
        exit_code,
        has_expired: outcome == WaitOutcome::Expired,
        is_cancelled: outcome == WaitOutcome::Cancelled,
    })
}

/// 기한까지 자식이 끝났는지 기다림. 기한 초과·취소이면 트리를 끝내고 그 결과를 돌려줌.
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
        match spawned.child.try_wait() {
            Ok(Some(_)) => return Ok(WaitOutcome::Done),
            Ok(None) if started.elapsed() >= deadline => {
                spawned.kill_tree()?;
                return Ok(WaitOutcome::Expired);
            }
            Ok(None) => std::thread::sleep(poll),
            Err(_) => return Ok(WaitOutcome::Done),
        }
    }
}

/// pipe를 끝까지 읽어 UTF-8 본문으로 만듦. 없거나 읽기 실패는 빈 본문.
fn read_pipe<S>(mut stream: Option<S>) -> String
where
    S: Read,
{
    let Some(stream) = stream.as_mut() else {
        return String::new();
    };
    let mut bytes = Vec::new();
    if stream.read_to_end(&mut bytes).is_err() {
        return String::new();
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// 읽기 스레드를 기다려 본문을 받음. 스레드 패닉은 빈 본문.
fn join_reader(thread: std::thread::JoinHandle<String>) -> String {
    thread.join().unwrap_or_default()
}
