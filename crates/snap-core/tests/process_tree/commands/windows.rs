//! Windows 트리 종료 시험 명령. `cmd.exe` 기준 짧은 표준 명령만 둠.
//! 손자가 마커 파일을 늦게 쓰게 하고, 셸은 그 사이 살아 있게 한다.

use crate::commands::MARKER_FILE;

/// 손자가 6초 뒤에 마커를 쓰고, 셸은 4초 동안 살아 있는 명령.
pub fn tree_command() -> String {
    format!(
        "start /b cmd /c \"ping -n 8 127.0.0.1 >nul && echo leak > {MARKER_FILE}\" & ping -n 6 127.0.0.1 >nul"
    )
}

/// 셸은 바로 나가고, 셸이 띄운 자식이 6초 뒤에 마커를 쓰는 명령.
/// 드롭으로 닫는 Job Object에 직접 할당된 셸이 남음을 확인하는 데 씀.
pub fn child_command() -> String {
    format!("start /b cmd /c \"ping -n 8 127.0.0.1 >nul && echo leak > {MARKER_FILE}\" & echo done")
}
