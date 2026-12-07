//! 웹 검색 요청 전송. 설정에서 받은 주소로 요청을 보내고 결과 목록을 받음.
//!
//! 셀프호스트와 외부 서비스 모두 주소를 설정에서 받는다. 외부 서비스만 키를
//! 인증 헤더로 함께 보낸다. 시간 상한은 웹 읽기와 같은 값(`WEB_HEADER_WAIT_SECONDS`)을 씀.

use std::time::Duration;

use reqwest::Client;
use serde_json::Value;
use serde_json::json;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use crate::consts::request::AUTH_HEADER;
use crate::consts::request::AUTH_SCHEME;
use crate::consts::request::BODY_LIMIT_KEY;
use crate::consts::request::BODY_QUERY_KEY;
use crate::consts::request::SEARCH_LINK_KEY;
use crate::consts::request::SEARCH_RESULTS_KEY;
use crate::consts::request::SEARCH_SNIPPET_KEY;
use crate::consts::request::SEARCH_TITLE_KEY;
use crate::consts::web::WEB_HEADER_WAIT_SECONDS;
use crate::tools::web::search::types::SearchHit;

/// 요청 목표. 보낼 주소와 선택으로 붙는 키. 소유권을 들고 흐름 안에서만 씀.
pub(crate) struct SearchTarget {
    /// 보낼 검색 주소. 설정에서 받은 값.
    pub url: String,

    /// 외부 서비스일 때 붙이는 키. 셀프호스트는 없음.
    pub key: Option<String>,
}

/// 백엔드로 검색 요청을 보내고 결과 목록을 받음. 실패·취소·시간 초과는 빈 목록.
/// 주소와 키는 전부 설정에서 이미 받은 값을 넘겨 받음.
pub(crate) async fn fetch(
    target: &SearchTarget,
    query: &str,
    limit: usize,
    cancel: &CancellationToken,
) -> Vec<SearchHit> {
    let body = json!({ BODY_QUERY_KEY: query, BODY_LIMIT_KEY: limit });
    let mut request = Client::new().post(&target.url).json(&body);
    if let Some(key) = &target.key {
        request = request.header(AUTH_HEADER, format!("{AUTH_SCHEME} {key}"));
    }
    let sent = tokio::select! {
        () = cancel.cancelled() => return Vec::new(),
        sent = timeout(Duration::from_secs_f64(WEB_HEADER_WAIT_SECONDS), request.send()) => sent,
    };
    let Ok(Ok(response)) = sent else {
        return Vec::new();
    };
    let Ok(value) = response.json::<Value>().await else {
        return Vec::new();
    };
    hits_of(&value)
}

/// 응답 값에서 결과 항목 목록을 꺼냄. 표가 아니거나 값이 없으면 빈 목록.
fn hits_of(value: &Value) -> Vec<SearchHit> {
    let Some(items) = value.get(SEARCH_RESULTS_KEY).and_then(Value::as_array) else {
        return Vec::new();
    };
    items.iter().filter_map(hit_of).collect()
}

/// 응답 항목 하나에서 결과 한 건을 만듦. 링크가 없으면 건너뜀.
fn hit_of(item: &Value) -> Option<SearchHit> {
    let link = item.get(SEARCH_LINK_KEY)?.as_str()?.to_owned();
    let title = text_of(item, SEARCH_TITLE_KEY);
    let snippet = text_of(item, SEARCH_SNIPPET_KEY);
    Some(SearchHit::new(title, link, snippet))
}

/// 문자열 칸을 읽음. 없거나 문자열이 아니면 빈 문자열.
fn text_of(item: &Value, key: &str) -> String {
    item.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}
