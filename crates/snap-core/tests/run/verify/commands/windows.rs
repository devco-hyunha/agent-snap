//! Windows 검증 명령 시험 셸 명령. `cmd.exe` 기준 짧은 표준 명령만 둠.

/// 실패(종료 코드 3)로 나가는 명령.
pub const FAILURE_COMMAND: &str = "exit /B 3";
