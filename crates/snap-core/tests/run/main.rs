//! 단발 실행 시험 묶음. 명세 조립·루프 출력·첫 대상 고르기를 파일로 나눔.
#![allow(dead_code)] // 경로나열 재료 중 일부만 쓰는 트리가 있어 허용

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

#[path = "../tools/fake_tool.rs"]
mod fake_tool;
#[path = "../tools/static_approver.rs"]
mod static_approver;

mod context_layers;
mod health_client;
mod health_url;
mod health_wait;
mod loop_outcome;
mod materials;
mod mocks;
mod once_approve;
mod once_async_approve;
mod once_key;
mod request;
mod select;
mod target;
mod toolset;
mod verify;
