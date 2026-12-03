//! Windows 시험 셸 명령. `cmd.exe` 기준 짧은 표준 명령만 둠.

use crate::commands::LONG_LINE;

/// 작업 폴더의 파일을 읽는 짧은 표준 명령.
pub const READ_FILE_COMMAND: &str = "type .env";

/// 성공하지 않는 종료 코드로 나가는 짧은 표준 명령.
pub const FAILURE_COMMAND: &str = "exit /B 3";

/// 실행 기한 시험이 쓰는 짧은 대기 명령.
pub const LONG_COMMAND: &str = "ping -n 10 127.0.0.1 >nul";

/// 잘림 시험용 반복 명령. 한 줄을 같은 개수만큼 반복해 출력함.
pub fn long_output_command(lines: usize) -> String {
    format!("for /L %i in (1,1,{lines}) do @echo {LONG_LINE}")
}

/// 표준 입력을 읽는 짧은 표준 명령. 입력이 닫히면 바로 끝남.
pub const STDIN_READ_COMMAND: &str = "findstr \".\"";
