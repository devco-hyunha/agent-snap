//! 환경 변수 창구 시험. `SNAP_SERVER_TOKEN` 우선·빈 값 미설정과 같은 대우.
//! 환경 변수는 프로세스 전역이라 `unsafe` 없이 자식 프로세스로 확인.
use snap_core::consts::auth::AUTH_TOKEN_ENV_KEY;

/// 환경 변수가 자격 파일보다 우선함. 파일이 있어도 변수 값을 씀.
#[test]
fn env_token_wins_over_file() {
    let dir = temp_dir_with_file_token("file-token");

    let got = run_child(dir.path(), Some("env-token"));

    assert_eq!(got.trim(), "env-token");
}

/// 빈 환경 변수 값은 미설정과 같이 자격 파일로 되돌아감.
#[test]
fn empty_env_falls_back_to_file() {
    let dir = temp_dir_with_file_token("file-token");

    let got = run_child(dir.path(), Some(""));

    assert_eq!(got.trim(), "file-token");
}

/// 환경 변수가 없고 파일도 없으면 토큰 없음.
#[test]
fn absent_env_without_file_is_missing() {
    let dir = tempfile::tempdir().expect("test creates temp dir");

    let got = run_child(dir.path(), None);

    assert_eq!(got.trim(), "missing");
}

/// 자식 프로세스로 토큰 읽기를 돌림. `env_value`가 `None`이면 변수를 지운 환경으로 실행.
#[allow(clippy::expect_used)] // 시험 재료 준비. 실패하면 그 자체가 결함이다.
fn run_child(dir: &std::path::Path, env_value: Option<&str>) -> String {
    let mut command = std::process::Command::new(child_binary());
    command.arg(dir).env_remove(AUTH_TOKEN_ENV_KEY);
    if let Some(value) = env_value {
        command.env(AUTH_TOKEN_ENV_KEY, value);
    }
    let output = command.output().expect("test runs child process");
    String::from_utf8_lossy(&output.stdout).to_string()
}

/// 자식 프로세스 실행 파일(`auth_child` 시험 타깃) 경로. 실행 파일만 고름.
/// 같은 실행 파일은 `current_exe`의 해시가 붙은 이름을 그대로 씀.
#[allow(clippy::expect_used)] // 시험 재료 준비. 실패하면 그 자체가 결함이다.
fn child_binary() -> std::path::PathBuf {
    let current = std::env::current_exe().expect("test finds its own binary");
    let parent = current.parent().expect("test binary lives in a folder");
    let found = std::fs::read_dir(parent)
        .expect("test reads its binary folder")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .find(|path| is_auth_child_exe(path));
    found.expect("auth_child binary must exist next to this test")
}

/// `auth_child` 타깃 실행 파일인지. 해시가 붙은 이름(`auth_child-<해시>`)만 맞음.
/// 실행 파일 확장자는 OS별로 다름: Windows는 `.exe`, 리눅스는 확장자 없음.
/// 리눅스 실행 파일은 `.d`·`.rmeta`처럼 접두 뒤에 확장자가 있어 걸러진다.
fn is_auth_child_exe(path: &std::path::Path) -> bool {
    let ext = path
        .extension()
        .map(|ext| ext.to_string_lossy().to_string());
    let is_executable = match ext.as_deref() {
        Some("exe") => cfg!(windows),
        None => cfg!(not(windows)),
        _ => false,
    };
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_default();
    is_executable && stem.starts_with("auth_child")
}

/// 자격 파일이 있는 임시 설정 폴더.
#[allow(clippy::expect_used)] // 시험 재료 준비. 실패하면 그 자체가 결함이다.
fn temp_dir_with_file_token(token: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("test creates temp dir");
    std::fs::write(
        dir.path().join("credentials.jsonc"),
        format!("{{ \"server_token\": \"{token}\" }}"),
    )
    .expect("test writes credentials file");
    dir
}
