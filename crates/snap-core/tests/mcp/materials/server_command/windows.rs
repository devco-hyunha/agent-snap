//! Windows 전용: 배치를 자식 기동 명령으로 준비.

use super::relay_script::relay_script_body;

/// 레거시 서버 중계 명령 준비: 임시 폴더에 스크립트와 배치를 씀.
/// 반환값은 선언의 `command`에 그대로 넣음.
#[allow(clippy::expect_used)]
pub(crate) fn legacy_server_command(folder: &std::path::Path) -> String {
    let script = write_relay_script(folder);
    let batch = write_relay_batch(folder, &script);
    batch.to_string_lossy().into_owned()
}

/// 레거시 서버 본문을 파이썬 표준 입력 스크립트로 씀.
/// 스크립트는 표준 입출력에서 한 줄씩 읽어 정해진 순서로 답함.
#[allow(clippy::expect_used)]
fn write_relay_script(folder: &std::path::Path) -> std::path::PathBuf {
    let path = folder.join("legacy_server_relay.py");
    std::fs::write(&path, relay_script_body()).expect("test writes server relay script");
    path
}

/// 스크립트를 파이썬 표준 입력으로 돌리는 배치 파일.
/// 인자 없이 자기 스크립트만 돌려서 자식이 시험을 다시 도는 경로가 없음.
#[allow(clippy::expect_used)]
fn write_relay_batch(folder: &std::path::Path, script: &std::path::Path) -> std::path::PathBuf {
    let path = folder.join("legacy_server_relay.cmd");
    let text = script.to_string_lossy().into_owned();
    let body = format!("@echo off\r\npython -u \"{text}\"\r\n");
    std::fs::write(&path, body).expect("test writes server relay batch");
    path
}
