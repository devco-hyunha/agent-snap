//! 단발 실행 키 해석 경로 시험. 파일 없음·깨진 파일·정상 파일 결과를 확인.

use std::fs;

use snap_core::config::credentials::credentials_path;
use snap_core::config::read_credentials;
use snap_core::config::resolve_api_key;

/// 파일 없음: 키 없이 진행(키 없음)으로 이어가는지 확인.
#[test]
fn missing_file_proceeds_without_key() {
    let dir = tempfile::tempdir().expect("test builds temp dir");

    let key =
        resolve_api_key(read_credentials(dir.path()), "primary").expect("test maps missing file");

    assert!(key.is_none(), "missing file means no key");
}

/// 깨진 파일: 키 없이 진행하지 않고 오류로 드러나는지 확인.
#[test]
fn broken_file_fails_loudly() {
    let dir = tempfile::tempdir().expect("test builds temp dir");
    let path = credentials_path(dir.path());
    fs::write(&path, "{ \"api_keys\": }").expect("test writes broken credentials");

    let result = resolve_api_key(read_credentials(dir.path()), "primary");

    assert!(result.is_err(), "broken file must surface as error");
}

/// 깨진 파일에 BOM이 있어도 파싱은 성공하는지 확인(오류는 구조 실패만).
#[test]
fn bom_prefixed_file_parses_and_resolves() {
    let dir = tempfile::tempdir().expect("test builds temp dir");
    let path = credentials_path(dir.path());
    fs::write(
        &path,
        "\u{FEFF}{ \"api_keys\": { \"primary\": \"primary-value\" } }",
    )
    .expect("test writes bom-prefixed credentials");

    let key = resolve_api_key(read_credentials(dir.path()), "primary")
        .expect("test resolves key from bom-prefixed file");

    assert_eq!(key.expect("test expects a key").expose(), "primary-value");
}

/// 정상 파일: 키가 조회되는지 확인.
#[test]
fn valid_file_resolves_key() {
    let dir = tempfile::tempdir().expect("test builds temp dir");
    let path = credentials_path(dir.path());
    fs::write(
        &path,
        "{ \"api_keys\": { \"primary\": \"primary-value\" } }",
    )
    .expect("test writes valid credentials");

    let key = resolve_api_key(read_credentials(dir.path()), "primary")
        .expect("test resolves key from valid file");

    assert_eq!(key.expect("test expects a key").expose(), "primary-value");
}
