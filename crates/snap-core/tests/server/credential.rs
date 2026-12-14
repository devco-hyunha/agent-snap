//! 서버 토큰 자격 읽기 시험. 자격 파일 칸 읽기·거부·값 미포출.
use snap_core::consts::auth::AUTH_TOKEN_KEY;
use snap_core::server::auth::credential::AuthCredentialError;
use snap_core::server::auth::credential::auth_token_from_str;
use snap_core::server::auth::credential::read_auth_token;

const TOKEN: &str = "test-token-value";

#[test]
fn reads_token_from_credentials_file() {
    let dir = temp_dir_with_credentials(&format!("{{ \"{AUTH_TOKEN_KEY}\" : \"{TOKEN}\" }}"));

    let got = read_auth_token(dir.path()).expect("test reads token from file");

    assert_eq!(got.expose(), TOKEN);
}

#[test]
fn missing_file_is_missing_error() {
    let dir = tempfile::tempdir().expect("test creates temp dir");

    let got = read_auth_token(dir.path()).expect_err("test expects missing token");

    assert_eq!(got, AuthCredentialError::Missing);
}

#[test]
fn absent_key_is_missing_error() {
    let dir = temp_dir_with_credentials(r#"{ "api_keys": { "home": "value" } }"#);

    let got = read_auth_token(dir.path()).expect_err("test expects missing token");

    assert_eq!(got, AuthCredentialError::Missing);
}

#[test]
fn empty_token_is_empty_error() {
    let dir = temp_dir_with_credentials(&format!("{{ \"{AUTH_TOKEN_KEY}\" : \"\" }}"));

    let got = read_auth_token(dir.path()).expect_err("test expects empty token error");

    assert_eq!(got, AuthCredentialError::Empty);
}

#[test]
fn non_string_token_is_shape_error() {
    let dir =
        temp_dir_with_credentials(&format!("{{ \"{AUTH_TOKEN_KEY}\" : {{ \"nested\": 1 }} }}"));

    let got = read_auth_token(dir.path()).expect_err("test expects shape error");

    assert_eq!(got, AuthCredentialError::InvalidShape);
}

#[test]
fn unparsable_file_is_unreadable_error() {
    let dir = temp_dir_with_credentials("{ broken");

    let got = read_auth_token(dir.path()).expect_err("test expects unreadable error");

    assert_eq!(got, AuthCredentialError::Unreadable);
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
