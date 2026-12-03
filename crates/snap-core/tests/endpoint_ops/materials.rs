//! 설정 저장 연산 시험 공통 재료. 시험 폴더에 설정 파일을 놓고 설정 폴더 경로를 돌려주는 조립과 설정·자격 텍스트 상수를 둠.
//! 엔드포인트 연산·모델 연산 시험이 재사용하는 재료 파일.

use std::path::Path;
use std::path::PathBuf;

/// 엔드포인트 두 개가 있는 설정 텍스트.
/// 모델 연산 시험은 이 재료를 경로나열로 쓰되 두 상수는 쓰지 않아 죽은 코드로 남음.
#[allow(dead_code)]
pub(crate) const TWO_ENDPOINTS: &str = "{\n  \"language\": \"ko\",\n  \"endpoints\": [\n    {\n      \"name\": \"local\",\n      \"base_url\": \"http://127.0.0.1:11434/v1\",\n      \"kind\": \"ollama\"\n    },\n    {\n      \"name\": \"studio\",\n      \"base_url\": \"http://127.0.0.1:1234/v1\",\n      \"kind\": \"lmstudio\"\n    }\n  ]\n}";

/// 키가 둘 있는 자격 파일 텍스트.
/// 모델 연산 시험은 이 재료를 경로나열로 쓰되 두 상수는 쓰지 않아 죽은 코드로 남음.
#[allow(dead_code)]
pub(crate) const TWO_KEYS: &str = "{\n  \"api_keys\": {\n    \"local\": \"local-value\",\n    \"studio\": \"studio-value\"\n  }\n}";

/// 시험 폴더에 `snap` 설정 폴더를 만들고 `snap.jsonc`를 쓴 뒤 설정 폴더 경로를 돌려줌.
#[allow(clippy::expect_used)]
pub(crate) fn write_config(base: &Path, text: &str) -> PathBuf {
    let config_dir = base.join("snap");
    std::fs::create_dir_all(&config_dir).expect("test creates config folder");
    std::fs::write(config_dir.join("snap.jsonc"), text).expect("test writes config file");
    config_dir
}
