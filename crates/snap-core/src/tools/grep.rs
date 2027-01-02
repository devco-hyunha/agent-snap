//! `grep` 도구. ripgrep 기본(숨김·바이너리 건너뛰기, `.gitignore` 존중).
//! 결과 상한 3종(`-m`·`-M`·`--max-bytes`)만 인자로 받음.

use serde_json::Value;
use serde_json::json;

use crate::consts::arguments::MAX_MATCHES_KEY;
use crate::consts::arguments::PATTERN_KEY;
use crate::consts::search::SEARCH_MAX_OUTPUT_CHARS;
use crate::locale::search::SEARCH_GREP_BAD_PATTERN;
use crate::locale::search::SEARCH_GREP_COUNT;
use crate::locale::search::SEARCH_GREP_LIMIT_NOTE;
use crate::locale::search::SEARCH_GREP_NO_MATCH;
use crate::locale::search::SEARCH_SCHEMA_MAX_BYTES;
use crate::locale::search::SEARCH_SCHEMA_MAX_COLUMNS;
use crate::locale::search::SEARCH_SCHEMA_MAX_MATCHES;
use crate::locale::search::SEARCH_SCHEMA_PATH;
use crate::locale::search::SEARCH_SCHEMA_PATTERN;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::guard::guarded_root;
use crate::tools::search::SearchReport;
use crate::tools::search::limits_of;
use crate::tools::search::search_files;
use crate::tools::support::texts::empty_argument_failure;
use crate::tools::support::texts::invalid_number_failure;
use crate::tools::support::texts::missing_argument_failure;
use crate::tools::truncate_outcome;

/// `grep` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct GrepText;

#[async_trait::async_trait]
impl Tool for GrepText {
    fn name(&self) -> &str {
        "grep"
    }

    fn description(&self) -> &str {
        "패턴 정규식으로 작업 폴더 안 줄을 찾음. 파일당 매치 줄·줄 길이·읽는 바이트 상한이 있음"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": SEARCH_SCHEMA_PATH},
                "pattern": {"type": "string", "description": SEARCH_SCHEMA_PATTERN},
                "max_matches": {"type": ["integer", "string"], "description": SEARCH_SCHEMA_MAX_MATCHES},
                "max_columns": {"type": ["integer", "string"], "description": SEARCH_SCHEMA_MAX_COLUMNS},
                "max_bytes": {"type": ["integer", "string"], "description": SEARCH_SCHEMA_MAX_BYTES},
                "case_insensitive": {"type": "boolean"},
                "include_glob": {"type": "string"},
                "context_lines": {"type": "integer"},
                "files_only": {"type": "boolean"},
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
        let Some(limits) = limits_of(arguments) else {
            return invalid_number_failure(MAX_MATCHES_KEY);
        };
        let case_insensitive = arguments
            .get("case_insensitive")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let Ok(matcher) = grep::regex::RegexMatcherBuilder::new()
            .case_insensitive(case_insensitive)
            .build(pattern)
        else {
            return failure(format!("{SEARCH_GREP_BAD_PATTERN}: {pattern}"));
        };
        let root = match guarded_root(context, arguments) {
            Ok(root) => root,
            Err(outcome) => return outcome,
        };
        let Some(SearchReport {
            matched_lines,
            body,
        }) = search_files(&root, &matcher, &limits)
        else {
            return failure(SEARCH_GREP_NO_MATCH.to_owned());
        };
        let header = format!("{SEARCH_GREP_COUNT}: {matched_lines}\n{SEARCH_GREP_LIMIT_NOTE}");
        truncate_outcome(&format!("{header}\n{body}"), SEARCH_MAX_OUTPUT_CHARS)
    }
}
