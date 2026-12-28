//! 윈도우 PTY 생성 직후 처리. ConPTY 출력을 막는 커서 위치 조회에 대한 정답을 즉시 보냄.

use std::io;
use std::io::Write;

/// 윈도우 ConPTY는 생성 직후 커서 위치 조회를 보내고 답이 올 때까지 출력을 멈춘다.
/// 정답(커서 위치 1행 1열 보고)을 즉시 보내 출력이 막히지 않게 한다.
pub fn send_spawn_report(mut writer: Box<dyn Write + Send>) -> io::Result<Box<dyn Write + Send>> {
    writer.write_all(b"\x1b[1;1R")?;
    writer.flush()?;
    Ok(writer)
}
