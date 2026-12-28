//! 대화형 표시 시험 묶음. 표시 조립·취소·승인 프롬프트·슬래시 커맨드·문구를 책임별 파일로 나눔.
//! 모의 서버 재료는 `mock_server` 시험과 같은 파일을 경로나열로 재사용함.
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

#[path = "../client/stream/payload.rs"]
mod payload;

/// 시험용 전송 시간 값. 루프 시험 재료(`tests/agent/loop/materials`)와 같은 값.
mod materials;

mod approval_prompt;
mod cancel;
mod command_dispatch;
mod command_notice;
mod command_queue;
mod compact_attempts;
mod compact_connect;
mod compact_constraints;
mod compact_history;
mod compact_pipeline;
mod compact_prune;
mod compact_run;
mod compact_summary;
mod display;
mod instruction_connect;
mod instruction_top;
mod interactive_loop_materials;
mod interactive_loop_step;
mod interactive_signal;
mod locale_keys;
mod model_switch;
mod model_switch_request;
mod models_discovery;
mod models_listing;
mod slash_command;
mod status_line;
mod switch_assemble;
mod switch_precompact_request;
mod switch_state;
mod switch_window;
mod threshold_config;
mod threshold_judge;
mod threshold_mock;
mod toggle_connect;
