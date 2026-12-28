//! 유닉스 PTY 생성 직후 처리. 생성 뒤 바로 보낼 보고가 없어 입력 창구를 그대로 돌려줌.

use std::io;
use std::io::Write;

/// 생성 직후 처리. 유닉스는 별도 처리가 없어 입력 창구를 그대로 돌려줌.
pub fn send_spawn_report(writer: Box<dyn Write + Send>) -> io::Result<Box<dyn Write + Send>> {
    Ok(writer)
}
