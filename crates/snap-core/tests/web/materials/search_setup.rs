//! 웹 검색 시험 재료 조립. `search` 설정 블록 텍스트를 검증 규칙으로 거쳐 설정으로 만듦.

use std::path::Path;

use snap_core::config::Config;

/// `search` 블록 텍스트 하나로 시험용 설정을 만듦. 블록 형식이 틀리면 파싱 실패.
#[allow(clippy::expect_used)]
pub fn search_config(search_block: &str) -> Config {
    let text = format!("{{\"search\":{search_block}}}");
    snap_core::config::config_from_str(&text, Path::new("snap.jsonc"))
        .expect("test search config parses")
}
