//! 웹 검색 백엔드 선택. `search` 설정 블록만으로 고름. 주소 값은 코드에 두지 않음.

use crate::config::types::SearchSettings;

/// 웹 검색 백엔드 종류. 기본은 없고 사용자가 설정으로 고름.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SearchBackend {
    /// 셀프호스트 검색 주소가 설정에 있음. 그 주소로 보냄.
    Selfhost,

    /// 외부 검색 서비스 주소와 키가 함께 설정에 있음. 그 주소로 보냄.
    External,
}

/// 설정 블록에서 백엔드 하나를 고름. 못 고르면 없음.
/// 우선순위는 셀프호스트 주소, 그 다음 외부 서비스 주소+키.
pub(crate) fn select_backend(search: &SearchSettings) -> Option<SearchBackend> {
    if has_text(&search.url) {
        return Some(SearchBackend::Selfhost);
    }
    let has_service = has_text(&search.service_url);
    let has_key = has_text(&search.key);
    match (has_service, has_key) {
        (true, true) => Some(SearchBackend::External),
        _ => None,
    }
}

/// 비밀 값 칸이 있고 값이 비어 있지 않은지.
fn has_text(value: &Option<crate::config::secret_string::SecretString>) -> bool {
    value
        .as_ref()
        .is_some_and(|secret| !secret.expose().trim().is_empty())
}
