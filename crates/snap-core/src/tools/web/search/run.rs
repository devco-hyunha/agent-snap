//! 웹 검색 실행 흐름. 런타임 하나를 띄워 요청을 보내고 결과를 잘림 규칙으로 만듦.

use crate::config::secret_string::SecretString;
use crate::config::types::SearchSettings;
use crate::consts::limits::WEB_MAX_BYTES;
use crate::locale::web::WEB_SEARCH_FAILED;
use crate::locale::web::WEB_SEARCH_NO_RESULTS;
use crate::locale::web::WEB_SEARCH_UNAVAILABLE;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::outcome::truncate_outcome;
use crate::tools::success;
use crate::tools::web::search::backend;
use crate::tools::web::search::backend::SearchBackend;
use crate::tools::web::search::query;
use crate::tools::web::search::query::SearchTarget;
use crate::tools::web::search::types::SearchHit;

/// 컨텍스트 설정으로 검색을 돌리고 결과를 잘림 규칙으로 만듦.
/// 설정 블록에 못 고르면 그 자리에서 사용 불가 안내로 끝냄(기본 백엔드 없음).
pub(crate) fn run_search(
    context: &ToolContext<'_>,
    query: &str,
    max_results: usize,
) -> ToolOutcome {
    let Some(search) = context.config.search.as_ref() else {
        return failure(WEB_SEARCH_UNAVAILABLE.to_owned());
    };
    let Some(kind) = backend::select_backend(search) else {
        return failure(WEB_SEARCH_UNAVAILABLE.to_owned());
    };
    let target = target_of(search, kind);
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return failure(WEB_SEARCH_FAILED.to_owned());
    };
    let hits = runtime.block_on(query::fetch(&target, query, max_results, &context.cancel));
    assemble(hits)
}

/// 백엔드별로 보낼 목표(주소, 키)를 만듦. 빈 값은 잘라내고 앞뒤 공백을 제거함.
fn target_of(search: &SearchSettings, kind: SearchBackend) -> SearchTarget {
    match kind {
        SearchBackend::Selfhost => SearchTarget {
            url: trimmed(&search.url),
            key: None,
        },
        SearchBackend::External => SearchTarget {
            url: trimmed(&search.service_url),
            key: Some(trimmed(&search.key)),
        },
    }
}

/// 비밀 값 칸에서 값을 읽음. 칸이 없으면 빈 문자열.
fn trimmed(value: &Option<SecretString>) -> String {
    value
        .as_ref()
        .map(|secret| secret.expose().trim().to_owned())
        .unwrap_or_default()
}

/// 결과 목록을 한 줄 요약 텍스트로 조립해 잘림 규칙으로 결과를 만듦.
fn assemble(hits: Vec<SearchHit>) -> ToolOutcome {
    if hits.is_empty() {
        return failure(WEB_SEARCH_NO_RESULTS.to_owned());
    }
    let text = super::format::lines_of(&hits);
    if text.chars().count() <= WEB_MAX_BYTES {
        return success(text);
    }
    truncate_outcome(&text, WEB_MAX_BYTES)
}
