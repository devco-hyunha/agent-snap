//! 서버 토큰 자격 읽기 시험. 자격 파일 칸 읽기·거부·값 미포출.
//! 환경 변수는 프로세스 전역이라 파일 쪽 시험은 자식 프로세스(변수 제거)로 돌려 환경 잔여와 무관하게 만든다.
use snap_core::consts::auth::AUTH_TOKEN_ENV_KEY;
use snap_core::consts::auth::AUTH_TOKEN_KEY;
use snap_core::server::auth::credential::AuthCredentialError;
use snap_core::server::auth::credential::auth_token_from_str;

const TOKEN: &str = "test-token-value";

#[test]
fn reads_token_from_credentials_file() {
    let dir = temp_dir_with_credentials(&format!("{{ \"{AUTH_TOKEN_KEY}\" : \"{TOKEN}\" }}"));

    let got = run_child(dir.path(), None);

    assert_eq!(got.trim(), TOKEN);
}

#[test]
fn missing_file_is_missing_error() {
    let dir = tempfile::tempdir().expect("test creates temp dir");

    let got = run_child(dir.path(), None);

    assert_eq!(got.trim(), "missing");
}

#[test]
fn absent_key_is_missing_error() {
    let dir = temp_dir_with_credentials(r#"{ "api_keys": { "home": "value" } }"#);

    let got = run_child(dir.path(), None);

    assert_eq!(got.trim(), "missing");
}

#[test]
fn empty_token_is_empty_error() {
    let dir = temp_dir_with_credentials(&format!("{{ \"{AUTH_TOKEN_KEY}\" : \"\" }}"));

    let got = run_child(dir.path(), None);

    assert_eq!(got.trim(), "empty");
}

#[test]
fn non_string_token_is_shape_error() {
    let dir =
        temp_dir_with_credentials(&format!("{{ \"{AUTH_TOKEN_KEY}\" : {{ \"nested\": 1 }} }}"));

    let got = run_child(dir.path(), None);

    assert_eq!(got.trim(), "other-error");
}

#[test]
fn unparsable_file_is_unreadable_error() {
    let dir = temp_dir_with_credentials("{ broken");

    let got = run_child(dir.path(), None);

    assert_eq!(got.trim(), "other-error");
}

#[test]
fn string_parser_separates_empty_from_missing() {
    let missing = auth_token_from_str("{}").expect("test parses no token");
    let empty = auth_token_from_str(r#"{ "server_token": "" }"#)
        .expect_err("test expects empty token error");

    assert!(missing.is_none());
    assert_eq!(empty, AuthCredentialError::Empty);
}

#[test]
fn error_message_hides_token_value() {
    let message = AuthCredentialError::InvalidShape.to_string();

    assert!(
        !message.contains(TOKEN),
        "message must not carry the token value"
    );
}

/// 자격 파일이 있는 임시 설정 폴더.
#[allow(clippy::expect_used)] // 시험 재료 준비. 실패하면 그 자체가 결함이다.
fn temp_dir_with_credentials(text: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("test creates temp dir");
    std::fs::write(dir.path().join("credentials.jsonc"), text)
        .expect("test writes credentials file");
    dir
}

/// 자식 프로세스로 토큰 읽기를 돌림. 부모 프로세스의 환경 변수 잔여가 시험을 오염시키지 않게
/// 변수를 지운 환경으로 실행한다(자식 실행 파일 찾는 방식은 credential_env 시험과 같음).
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
