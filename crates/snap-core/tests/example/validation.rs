//! 예시 파일 시험. 예시 파일이 검증을 지남.
use snap_core::config::config_from_str;

use crate::example_file;

#[test]
fn example_file_passes_validation() {
    let path = example_file();
    let text = std::fs::read_to_string(&path).expect("test reads example file");

    let config = config_from_str(&text, &path).expect("test expects example file to pass");

    assert_eq!(config.language, "ko");
    assert_eq!(config.endpoints.len(), 2);
    assert_eq!(config.endpoints[0].models.len(), 1);
    assert_eq!(config.endpoints[1].models.len(), 1);
    assert_eq!(config.http.retries, 3);
}
