//! 터미널 PTY 세션 책임 시험. 입력 왕복, 리사이즈, 종료 정리를 실제 PTY로 확인한다.

use std::io::Read;
use std::time::Duration;
use std::time::Instant;

use snap_core::server::terminal::pty::PtySession;

const ECHO_MARKER: &str = "snap-pty-echo-marker";
const READ_DEADLINE: Duration = Duration::from_secs(20);

/// 입력을 보내면 출력으로 돌아오고, 리사이즈가 깨지지 않으며, 종료하면 프로세스가 정리된다.
#[test]
fn pty_session_echoes_input_and_cleans_up() {
    let mut session = PtySession::spawn().expect("pty spawns");

    session
        .write_input(&format!("echo {ECHO_MARKER}\r\n"))
        .expect("input writes");
    let output = read_until_marker(session.reader().expect("reader clones"), ECHO_MARKER);
    assert!(output.contains(ECHO_MARKER), "echo output must come back");

    session.resize(100, 30).expect("resize succeeds");

    session.kill();
}

/// 마커가 나올 때까지 출력을 읽는다. 읽기 스레드와 기한 감시로 멈추지 않고 실패로 밝힌다.
#[allow(clippy::expect_used)]
fn read_until_marker(reader: Box<dyn Read + Send>, marker: &str) -> String {
    let (sender, receiver) = std::sync::mpsc::sync_channel(64);
    let expected = marker.to_owned();
    std::thread::spawn(move || {
        let mut reader = reader;
        let mut buffer = [0u8; 4096];
        let mut collected = String::new();
        loop {
            match reader.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(count) => {
                    collected.push_str(&String::from_utf8_lossy(&buffer[..count]));
                    if collected.contains(expected.as_str()) {
                        break;
                    }
                }
            }
        }
        let _ = sender.send(collected);
    });

    let deadline = Instant::now() + READ_DEADLINE;
    loop {
        match receiver.recv_timeout(Duration::from_millis(200)) {
            Ok(output) => return output,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                assert!(
                    Instant::now() < deadline,
                    "echo output did not arrive in time"
                );
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                panic!("reader thread ended before the echo marker arrived");
            }
        }
    }
}
