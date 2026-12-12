//! 레거시 MCP 서버 명령 재료: OS별 파일 선언·재수출 골격.
//! 세션은 선언의 `command`를 자식으로 띄우고 표준 입출력으로 대화.
//! 자식은 서버 노릇만 하므로 시험을 다시 도는 경로가 없음.

mod relay_script;

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub(crate) use unix::legacy_server_command;
#[cfg(windows)]
pub(crate) use windows::legacy_server_command;
