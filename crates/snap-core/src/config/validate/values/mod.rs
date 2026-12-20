//! 값 규칙 검증. `kind`·`reasoning`·`base_url`·`sampling`·`http`·`agent`·`context`·`extra`·`language`·`context_window`·`tool_call_form`·`monitor` 확인.

mod agent;
mod context;
mod endpoint;
mod http;
mod language;
mod model;
mod monitor;
mod num;
mod sampling;
mod search;
mod server;

use serde_json::Value;

use crate::config::validate::error::ValidationError;
use crate::config::validate::values::agent::check_agent;
use crate::config::validate::values::context::check_context;
use crate::config::validate::values::endpoint::check_endpoints;
use crate::config::validate::values::http::check_http;
use crate::config::validate::values::language::check_language;
use crate::config::validate::values::monitor::check_monitor;
use crate::config::validate::values::sampling::check_sampling;
use crate::config::validate::values::search::check_search;
use crate::config::validate::values::server::check_server;

/// 값 규칙 확인. 모르는 항목과 범위 밖 값을 이름만 밝히고 거부.
pub fn check_values(root: &Value) -> Result<(), ValidationError> {
    check_endpoints(root)?;
    check_sampling(root.get("sampling"), None)?;
    check_http(root.get("http"))?;
    check_agent(root.get("agent"))?;
    check_context(root.get("context"))?;
    check_monitor(root.get("monitor"))?;
    check_search(root.get("search"))?;
    check_server(root.get("server"))?;
    check_language(root)?;
    Ok(())
}
