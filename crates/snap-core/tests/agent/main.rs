//! 루프 시험 묶음. 왕복·인자·상한·온도·미지원·전환·본문 조립을 파일로 나눔.
//! 글자 형식 텍스트 프로토콜은 `text/` 하위에서 조립·전환·결과·복원으로 나누고, 모의 서버 재료는 `mock_server` 시험과 같은 파일을 경로나열로 재사용함.
#![allow(dead_code)]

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
#[path = "../tools/materials.rs"]
mod materials;
#[path = "../client/stream/payload.rs"]
mod payload;
#[path = "../tools/static_approver.rs"]
mod static_approver;

mod arguments;
mod broken_arguments;
mod chat_request;
mod fallback_candidate;
mod format_state;
mod instruction_index;
mod limits;
mod r#loop;
mod memory;
mod project;
mod prompt_wiring;
mod registry;
mod request_body;
mod response_chunks;
mod round_trip;
mod t2_wiring;
mod temperature;
mod text;
mod unsupported;
