//! 셸 스폰 결과 읽기·대기 로직. pipe를 끝까지 읽고 기한까지 자식을 기다림.
//!
//! 읽기는 pipe가 닫힐 때 끝남. 기한까지 자식이 안 끝나면 자식을 끝내 pipe를 닫음 → 읽기 스레드가 풀림.
//! 프로세스 트리 종료(Job Object)는 03-7 범위라 자식 하나만 끝냄.

use std::io::Read;
use std::process::Child;
use std::time::Duration;
use std::time::Instant;

use crate::consts::spawn::SPAWN_POLL_INTERVAL_MILLIS;
use crate::tools::spawn::report::PipedStreams;
use crate::tools::spawn::report::RunReport;

/// 자식을 기한까지 기다리고 합친 출력을 읽음.
///
/// 기한이 지나면 자식을 끝내고 읽은 만큼만 남김.
pub(crate) fn collect_output(
    mut child: Child,
    streams: PipedStreams,
    deadline: Duration,
) -> RunReport {
    let started = Instant::now();
    let PipedStreams { stdout, stderr } = streams;
    let stdout_thread = std::thread::spawn(move || read_pipe(stdout));
    let stderr_thread = std::thread::spawn(move || read_pipe(stderr));
    let has_expired = !wait_until_exit(&mut child, started, deadline);
    let stdout_text = join_reader(stdout_thread);
    let stderr_text = join_reader(stderr_thread);
    let exit_code = child.wait().ok().and_then(|status| status.code());
    RunReport {
        output: format!("{stdout_text}{stderr_text}"),
        exit_code,
        has_expired,
    }
}

/// 기한까지 자식이 끝났는지 기다림. 끝났으면 참, 기한을 넘기면 자식을 끝내고 거짓.
fn wait_until_exit(child: &mut Child, started: Instant, deadline: Duration) -> bool {
    let poll = Duration::from_millis(SPAWN_POLL_INTERVAL_MILLIS);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return true,
            Ok(None) if started.elapsed() >= deadline => {
                let _ = child.kill();
                return false;
            }
            Ok(None) => std::thread::sleep(poll),
            Err(_) => return true,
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
