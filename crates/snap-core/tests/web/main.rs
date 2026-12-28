//! 웹 도구 시험 묶음. 읽기·쓰기를 함께 둠. 모의 서버 재료는 `mock_server` 시험과
//! 같은 파일을 경로나열로 재사용(이 시험이 쓰는 부분만 확인하므로 남은 부분은 죽은 코드).
#![allow(dead_code)]

#[path = "../common/approver.rs"]
mod approver;

#[path = "approver.rs"]
mod write_approver;

mod materials;

#[path = "../mock_server/body.rs"]
mod body;
#[path = "../mock_server/connections.rs"]
mod connections;
#[path = "../mock_server/frame/mod.rs"]
mod frame;
#[path = "../mock_server/head/mod.rs"]
mod head;
#[path = "../mock_server/read.rs"]
mod read;
#[path = "../mock_server/recorder.rs"]
mod recorder;
#[path = "../mock_server/request_line.rs"]
mod request_line;
#[path = "../mock_server/response.rs"]
mod response;
#[path = "../mock_server/router.rs"]
mod router;
#[path = "../mock_server/script.rs"]
mod script;
#[path = "../mock_server/server.rs"]
mod server;
#[path = "../mock_server/state.rs"]
mod state;
#[path = "../mock_server/stop_frame.rs"]
mod stop_frame;
#[path = "../mock_server/store.rs"]
mod store;
#[path = "../mock_server/stream_step.rs"]
mod stream_step;
#[path = "../mock_server/types.rs"]
mod types;

mod args;
mod context;
mod fetch_text;
mod reject;
mod search_backend;
mod search_limit;
mod search_results;
mod ssrf;
mod truncation;
mod write_approval;
mod write_boundary;
