//! snap 데스크톱 앱 셸. Tauri 코어 프로세스가 코어를 링크하고 Axum 라우터를 같은 프로세스에서 띄움.
//! 역할별 파일: `cli_args`·`commands`(IPC)·`ignite`·`menu`·`server_state`·`setup`·`tray`.
pub mod cli_args;
pub mod commands;
pub mod ignite;
pub mod menu;
pub mod server_state;
pub mod setup;
pub mod setup_error;
pub mod tray;
