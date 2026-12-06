//! Windows 점검 대상 명령. `cmd.exe` 기준 짧은 표준 명령만 둠.

/// 실행 기한을 넘기는 만료 전환용 대기 명령. 전 구간 시험의 세션 등록 재료.
pub const LONG_COMMAND: &str = "ping -n 3 127.0.0.1 >nul";

/// 표준 출력 한 줄을 내보내고 바로 끝나는 짧은 표준 명령. 점검 대상 종료 확인용.
pub const SHORT_COMMAND: &str = "echo done";
