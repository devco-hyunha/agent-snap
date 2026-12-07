//! 웹 도구 선언과 재수출. 읽기(`web_fetch`)·쓰기(`web_write`)·검색(`web_search`)을 함께 둔다.
mod bridge;
mod cut;
mod fetch;
mod result;
mod search;
mod text;
mod tool;
mod tool_search;
mod tool_write;
mod types;
mod upload;

pub use tool::WebFetch;
pub use tool_search::WebSearch;
pub use tool_write::WebWrite;
