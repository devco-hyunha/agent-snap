//! 리눅스 전용: 셸 실행 파일을 자식 기동 명령으로 준비.
//!
//! 세션 코드는 선언의 `command`를 셸 없이 자식 프로그램 이름 그대로 띄움.
//! `python3 -u "스크립트"` 한 문자열은 그대로 넘길 수 없으므로, 리눅스에서도
//! 배치 대신 실행 권한을 가진 셸 파일 하나를 명령으로 쓴다(Windows와 같은
//! 단일 실행 파일 방식).

use super::relay_script::relay_script_body;

/// 레거시 서버 중계 명령 준비: 임시 폴더에 스크립트와 셸 실행 파일을 씀.
/// 반환값은 선언의 `command`에 그대로 넣음.
#[allow(clippy::expect_used)]
pub(crate) fn legacy_server_command(folder: &std::path::Path) -> String {
    let script = write_relay_script(folder);
    let runner = write_relay_runner(folder, &script);
    runner.to_string_lossy().into_owned()
}

/// 레거시 서버 본문을 파이썬 표준 입력 스크립트로 써서 경로를 돌려줌.
#[allow(clippy::expect_used)]
fn write_relay_script(folder: &std::path::Path) -> std::path::PathBuf {
    let path = folder.join("legacy_server_relay.py");
    std::fs::write(&path, relay_script_body()).expect("test writes server relay script");
    path
}

/// 스크립트를 `python3 -u`로 돌리는 셸 실행 파일.
/// 인자 없이 자기 스크립트만 돌려서 자식이 시험을 다시 도는 경로가 없음.
#[allow(clippy::expect_used)]
fn write_relay_runner(folder: &std::path::Path, script: &std::path::Path) -> std::path::PathBuf {
    let path = folder.join("legacy_server_relay.sh");
    let text = script.to_string_lossy().into_owned();
    let body = format!("#!/bin/sh\nexec python3 -u \"{text}\"\n");
    std::fs::write(&path, body).expect("test writes server relay shell runner");
    // 실행 권한 부여(자식이 셸 없이 직접 띄울 수 있게).
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = std::fs::metadata(&path)
        .expect("test reads shell runner metadata")
        .permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&path, permissions).expect("test marks shell runner executable");
    path
}
