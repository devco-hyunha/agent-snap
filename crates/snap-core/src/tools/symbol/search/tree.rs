//! 트리 기반 심볼 탐색. 파일 읽기→파싱→노드 스캔 순서만 맡음.
//! 파싱 실패·파서 없음은 `parsed: false`로 폴백 대상으로 표시함.

use std::path::Path;

use crate::tools::guard::OpenPath;
use crate::tools::symbol::parser::languages::cached_language;
use crate::tools::symbol::parser::languages::language_of_path;
use crate::tools::symbol::parser::scan::find_definitions;
use crate::tools::symbol::parser::scan::parse_tree;
use crate::tools::symbol::types::SymbolHit;

/// 트리 탐색 결과. 찾은 항목 목록과 파싱 성공 여부.
pub(crate) struct TreeOutcome<T> {
    /// 찾은 항목 목록. 없으면 빈 목록.
    pub hits: Vec<T>,

    /// 트리 파싱 성공 여부. 거짓이면 폴백 대상.
    pub parsed: bool,
}

/// 트리 탐색 실행. 읽기·파싱이 실패하면 폴백 대상으로 표시한 빈 결과.
#[must_use]
pub fn search_symbol(path: &Path, name: &str, kind: Option<&str>) -> TreeOutcome<SymbolHit> {
    tree_outcome(path, |text, language| {
        let tree = parse_tree(text, language)?;
        Some(
            find_definitions(&tree, text, name, kind)
                .into_iter()
                .map(SymbolHit::from)
                .collect(),
        )
    })
}

/// 파일 읽고 파싱 후 스캔 결과를 얻는 공통 경로. 정의·참조 탐색이 함께 씀.
pub(crate) fn tree_outcome<T>(
    path: &Path,
    scan: impl FnOnce(&str, tree_sitter::Language) -> Option<Vec<T>>,
) -> TreeOutcome<T> {
    let Some(language) = language_of_path(path).and_then(cached_language) else {
        return failed();
    };
    let Some(parent) = path.parent() else {
        return failed();
    };
    let opened = OpenPath::from_guarded(parent, path.to_path_buf());
    let Ok(text) = opened.read_text() else {
        return failed();
    };
    let Some(hits) = scan(&text, language) else {
        return failed();
    };
    TreeOutcome { hits, parsed: true }
}

/// 빈 파싱 실패 결과 칸.
fn failed<T>() -> TreeOutcome<T> {
    TreeOutcome {
        hits: Vec::new(),
        parsed: false,
    }
}
