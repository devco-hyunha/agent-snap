//! 웹 검색 결과 조립. 결과 목록을 한 줄 요약 텍스트로 만듦.

use crate::locale::web::WEB_SEARCH_LINK_MARK;
use crate::locale::web::WEB_SEARCH_SNIPPET_MARK;
use crate::locale::web::WEB_SEARCH_TITLE_MARK;
use crate::tools::web::search::types::SearchHit;

/// 결과 목록을 한 건당 한 줄 텍스트로 만듦. 빈 목록이면 빈 문자열.
pub(super) fn lines_of(hits: &[SearchHit]) -> String {
    hits.iter().map(line_of).collect::<Vec<String>>().join("\n")
}

/// 결과 한 건을 `타이틀 | 링크 | 요약` 한 줄로 만듦.
fn line_of(hit: &SearchHit) -> String {
    format!(
        "{WEB_SEARCH_TITLE_MARK}: {} | {WEB_SEARCH_LINK_MARK}: {} | {WEB_SEARCH_SNIPPET_MARK}: {}",
        hit.title, hit.link, hit.snippet
    )
}
