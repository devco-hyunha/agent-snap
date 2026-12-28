//! 웹 도구 선언과 재수출. 읽기(`web_fetch`)·쓰기(`web_write`)·검색(`web_search`)을 함께 둠.
mod bridge;
mod cut;
mod fetch;
mod ip_policy;
mod read;
mod result;
mod search;
mod ssrf;
mod ssrf_types;
mod text;
mod tool;
mod tool_search;
mod tool_write;
mod types;
mod upload;

pub use tool::WebFetch;
pub use tool_search::WebSearch;
pub use tool_write::WebWrite;
