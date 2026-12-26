//! snap 데스크톱 앱 셸. Tauri 코어 프로세스가 코어를 링크하고 Axum 라우터를 같은 프로세스에서 띄움.
//! 역할별 파일: `ignite`(Axum 점화)·`server_state`(점화 결과 보관)·`setup`(셸 조립).
pub mod ignite;
pub mod server_state;
pub mod setup;
pub mod setup_error;
