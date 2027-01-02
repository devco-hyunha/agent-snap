//! `grep` 검색 실행. 상한을 걸고 파일마다 검색해 한 본문으로 모음.
//! ripgrep 기본 자동 필터는 그대로. 상한 3종만 적용.

pub(crate) mod types;

pub(crate) use types::SearchLimits;
pub(crate) use types::SearchReport;

use std::path::Path;

use grep::matcher::Matcher;
use grep::printer::StandardBuilder;
use grep::searcher::SearcherBuilder;
use serde_json::Value;

use crate::consts::arguments::MAX_BYTES_KEY;
use crate::consts::arguments::MAX_COLUMNS_KEY;
use crate::consts::arguments::MAX_MATCHES_KEY;
use crate::consts::search::GREP_DEFAULT_MAX_BYTES;
use crate::consts::search::GREP_DEFAULT_MAX_COLUMNS;
use crate::consts::search::GREP_DEFAULT_MAX_MATCHES;
use crate::tools::support::arguments::positive_number;
use crate::tools::walk::relative;
use crate::tools::walk::walker;

/// 상한 인자 3종을 읽음. 기본값은 `consts::search` 값. 형식이 틀리면 없음.
pub(crate) fn limits_of(arguments: &Value) -> Option<SearchLimits> {
    let max_matches = positive_number(
        arguments,
        MAX_MATCHES_KEY,
        GREP_DEFAULT_MAX_MATCHES as usize,
    )?;
    let max_columns = positive_number(
        arguments,
        MAX_COLUMNS_KEY,
        GREP_DEFAULT_MAX_COLUMNS as usize,
    )?;
    let max_bytes = positive_number(arguments, MAX_BYTES_KEY, GREP_DEFAULT_MAX_BYTES as usize)?;
    let context_lines = arguments
        .get("context_lines")
        .and_then(Value::as_u64)
        .map_or(0, |n| n as usize);
    let files_only = arguments
        .get("files_only")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let include_glob = arguments
        .get("include_glob")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    Some(SearchLimits {
        max_matches,
        max_columns,
        max_bytes,
        context_lines,
        files_only,
        include_glob,
    })
}

/// 시작 폴더 아래 파일 하나씩 검색해 한 본문으로 모음. 매치 없으면 없음.
/// 상한에 걸리면 ripgrep이 줄을 건너뛰거나 매치 수만 남김.
pub(crate) fn search_files<M: Matcher>(
    root: &Path,
    matcher: &M,
    limits: &SearchLimits,
) -> Option<SearchReport> {
    let mut builder = SearcherBuilder::new();
    builder
        .max_matches(Some(limits.max_matches as u64))
        .max_bytes(Some(limits.max_bytes as u64));
    if limits.context_lines > 0 && !limits.files_only {
        builder
            .before_context(limits.context_lines)
            .after_context(limits.context_lines);
    }
    let mut searcher = builder.build();
    let mut printer = StandardBuilder::new()
        .path(true)
        .stats(true)
        .max_columns(Some(limits.max_columns as u64))
        .build_no_color(Vec::new());
    let include = limits.include_glob.as_deref().and_then(|pat| {
        let mut b = ignore::overrides::OverrideBuilder::new(root);
        b.add(pat).ok()?;
        b.build().ok()
    });
    let mut matched_lines = 0_u64;
    let mut matched_files = Vec::new();
    let mut written = false;
    for entry in walker(root).build().flatten() {
        if !entry.file_type().is_some_and(|kind| kind.is_file()) {
            continue;
        }
        let path = entry.path();
        let rel = relative(root, path);
        if let Some(ref ov) = include
            && !ov.matched(rel, false).is_whitelist()
        {
            continue;
        }
        let mut sink = printer.sink_with_path(matcher, rel);
        let Ok(()) = searcher.search_path(matcher, path, &mut sink) else {
            continue;
        };
        if let Some(stats) = sink.stats() {
            matched_lines += stats.matched_lines();
        }
        if sink.match_count() > 0 {
            written = true;
            if limits.files_only {
                matched_files.push(rel.display().to_string());
            }
        }
    }
    if !written {
        return None;
    }
    let body = if limits.files_only {
        matched_files.join("\n")
    } else {
        let bytes = printer.into_inner().into_inner();
        String::from_utf8_lossy(bytes.as_slice())
            .trim_end()
            .to_owned()
    };
    Some(SearchReport {
        matched_lines,
        body,
    })
}
