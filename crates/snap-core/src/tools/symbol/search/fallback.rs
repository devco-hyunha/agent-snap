//! 심볼 이름 그립 폴백 실행. 기존 `grep` 검색 파이프라인을 재사용함.
//! 정규식 예약 문자 처리는 `pattern`이 맡음.

use std::path::Path;

use crate::consts::search::GREP_DEFAULT_MAX_BYTES;
use crate::consts::search::GREP_DEFAULT_MAX_COLUMNS;
use crate::consts::symbol::SYMBOL_FALLBACK_MAX_MATCHES;
use crate::tools::search::SearchLimits;
use crate::tools::search::search_files;
use crate::tools::symbol::search::pattern::symbol_pattern;

/// 심볼 이름으로 작업 폴더를 텍스트 검색함. 결과와 실패 사유 코드를 함께 돌려줌.
/// 패턴 만들기 실패는 `pattern_failed`로 표시해 조용한 빈 결과로 넘기지 않음.
#[must_use]
pub fn grep_symbol(root: &Path, symbol: &str) -> (Vec<String>, Option<&'static str>) {
    let Ok(pattern) = symbol_pattern(symbol) else {
        return (Vec::new(), Some("pattern_failed"));
    };
    let Ok(matcher) = grep::regex::RegexMatcher::new(&pattern) else {
        return (Vec::new(), Some("pattern_failed"));
    };
    let limits = SearchLimits {
        max_matches: SYMBOL_FALLBACK_MAX_MATCHES as usize,
        max_columns: GREP_DEFAULT_MAX_COLUMNS as usize,
        max_bytes: GREP_DEFAULT_MAX_BYTES as usize,
        context_lines: 0,
        files_only: false,
        include_glob: None,
    };
    let Some(report) = search_files(root, &matcher, &limits) else {
        return (Vec::new(), None);
    };
    (report.body.lines().map(str::to_owned).collect(), None)
}
