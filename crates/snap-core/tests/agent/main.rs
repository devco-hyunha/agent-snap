//! 03-2 루프 시험 묶음. 왕복·인자 해석·상한·온도·미지원 감지·전환 후보·요청 본문 조립 책임을 각각의 파일로 둠.
//! 모의 서버 재료는 `mock_server` 시험과 같은 파일을 경로나열로 재사용한다.
#![allow(dead_code)]

#[path = "../mock_server/body.rs"]
mod body;
#[path = "../mock_server/connections.rs"]
mod connections;
#[path = "../mock_server/fixtures.rs"]
mod fixtures;
#[path = "../mock_server/recorder.rs"]
mod recorder;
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

#[path = "../tools/materials.rs"]
mod materials;
#[path = "../client/stream_payload.rs"]
mod stream_payload;

mod arguments;
mod broken_arguments;
mod chat_request;
mod fallback_candidate;
mod limits;
mod loop_materials;
mod round_trip;
mod temperature;
mod unsupported_status;
mod unsupported_stop;
