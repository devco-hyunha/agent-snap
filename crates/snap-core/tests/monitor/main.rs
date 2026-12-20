//! 감시 모듈 시험 묶음. 감지 결과 직렬화, 트레이트 형태, 채널 드롭 정책, 표시 지연 비교, 교정 루프를 파일로 나눔.
//! 모의 서버 재료는 `mock_server` 시험과 같은 파일을 경로나열로 재사용. 이 시험이 쓰는 부분만 확인하므로 재료의 남은 부분은 죽은 코드로 남김.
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

#[path = "../session/workspace.rs"]
mod workspace;

mod channel_drop;
mod correct;
mod delay;
mod evidence_shape;
mod language_drift;
mod language_mixed;
mod locale_phrases;
mod materials;
mod repetition;
mod roundtrip;
mod session_log;
mod shape;
mod tool_repeat;
mod wiring_delta;
mod wiring_sets;
mod wiring_step;
