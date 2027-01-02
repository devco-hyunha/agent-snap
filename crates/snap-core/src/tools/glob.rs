//! `glob` 도구. 패턴으로 파일 경로를 찾고 결과 경로 수 상한을 둠.
//! 고정 제외는 목록 도구와 같은 보행자.

use std::path::Path;
use std::path::PathBuf;

use ignore::overrides::OverrideBuilder;
use serde_json::Value;
use serde_json::json;

use crate::consts::arguments::PATTERN_KEY;
use crate::consts::search::GLOB_MAX_PATHS;
use crate::consts::search::SEARCH_MAX_OUTPUT_CHARS;
use crate::locale::search::SEARCH_GLOB_BAD_PATTERN;
use crate::locale::search::SEARCH_GLOB_COUNT;
use crate::locale::search::SEARCH_GLOB_NO_MATCH;
use crate::locale::search::SEARCH_GLOB_OMITTED;
use crate::locale::search::SEARCH_SCHEMA_PATH;
use crate::locale::search::SEARCH_SCHEMA_PATTERN;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::guard::guarded_root;
use crate::tools::support::texts::empty_argument_failure;
use crate::tools::support::texts::missing_argument_failure;
use crate::tools::truncate_outcome;
use crate::tools::walk::relative;
use crate::tools::walk::walker;

/// `glob` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct GlobPaths;

#[async_trait::async_trait]
impl Tool for GlobPaths {
    fn name(&self) -> &str {
        "glob"
    }

    fn description(&self) -> &str {
        "패턴과 일치하는 파일 경로를 찾음. 결과는 상한으로 자르고 넘친 수를 안내에 붙임"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": SEARCH_SCHEMA_PATH},
                "pattern": {"type": "string", "description": SEARCH_SCHEMA_PATTERN},
            },
            "required": ["pattern"],
        })
    }

    fn executes_writes(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let Some(pattern) = arguments.get(PATTERN_KEY).and_then(Value::as_str) else {
            return missing_argument_failure(PATTERN_KEY);
        };
        if pattern.is_empty() {
            return empty_argument_failure(PATTERN_KEY);
        }
        let root = match guarded_root(context, arguments) {
            Ok(root) => root,
            Err(outcome) => return outcome,
        };
        let Some(overrides) = overrides_of(&root, pattern) else {
            return failure(format!("{SEARCH_GLOB_BAD_PATTERN}: {pattern}"));
        };
        let paths = matched_paths(&root, &overrides);
        if paths.is_empty() {
            return failure(SEARCH_GLOB_NO_MATCH.to_owned());
        }
        truncate_outcome(&paths_text(&root, &paths), SEARCH_MAX_OUTPUT_CHARS)
    }
}

/// 시작 폴더 기준으로 패턴 override를 만듦. 패턴이 형식이 틀리면 없음.
fn overrides_of(root: &Path, pattern: &str) -> Option<ignore::overrides::Override> {
    let mut builder = OverrideBuilder::new(root);
    builder.add(pattern).ok()?;
    builder.build().ok()
}

/// 시작 폴더 아래에서 패턴과 일치하는 파일 경로를 수정 시각(`mtime`) 최신순으로 모음.
fn matched_paths(root: &Path, overrides: &ignore::overrides::Override) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = walker(root)
        .build()
        .flatten()
        .filter(|entry| entry.file_type().is_some_and(|kind| kind.is_file()))
        .map(|entry| entry.path().to_path_buf())
        .filter(|path| {
            overrides
                .matched(relative(root, path), false)
                .is_whitelist()
        })
        .collect();
    paths.sort_by(|a, b| {
        let ma = std::fs::metadata(a).and_then(|m| m.modified()).ok();
        let mb = std::fs::metadata(b).and_then(|m| m.modified()).ok();
        mb.cmp(&ma).then_with(|| a.cmp(b))
    });
    paths
}

/// 결과 본문을 조립함. 경로 수와 상한을 넘어 잘린 수를 앞에 붙임.
fn paths_text(root: &Path, paths: &[PathBuf]) -> String {
    let shown = paths.len().min(GLOB_MAX_PATHS);
    let omitted = paths.len() - shown;
    let body = paths
        .iter()
        .take(shown)
        .map(|path| relative(root, path).display().to_string())
        .collect::<Vec<String>>()
        .join("\n");
    let header = format!(
        "{SEARCH_GLOB_COUNT}: {}\n{SEARCH_GLOB_OMITTED}: {omitted}",
        paths.len()
    );
    format!("{header}\n{body}")
}
