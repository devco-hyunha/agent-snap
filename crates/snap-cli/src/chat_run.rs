//! 대화형 세션 실행 진입. 세션을 열거나 이어 가고 런타임을 띄워 순환을 호출함.

use std::path::Path;
use std::path::PathBuf;

use snap_core::agent::chat::LoopState;
use snap_core::config::Config;
use snap_core::locale::interactive::CHAT_ENDED;
use snap_core::locale::interactive::CHAT_STARTED;

use super::chat_loop::loop_until_end;
use super::chat_session::ChatSessionState;

/// 대화형 세션 실행. 세션을 열거나 이어 가고 전순환을 돌린 뒤 종료 문구를 보여 줌.
/// 반환 값은 종료 코드: 정상 0, 런타임·세션 준비 실패 1.
pub fn run_chat(parsed: &super::chat_args::ChatArgs, config: &Config, config_dir: &Path) -> i32 {
    println!("{CHAT_STARTED}");
    let working_dir = PathBuf::from(".");
    let mut session = match ChatSessionState::open(
        &working_dir,
        parsed.resume.as_deref(),
        parsed.model.as_deref(),
        config,
    ) {
        Ok(session) => session,
        Err(message) => {
            eprintln!("{message}");
            return 1;
        }
    };
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(_) => return 1,
    };
    let mut state = LoopState::new();
    runtime.block_on(loop_until_end(
        parsed,
        config,
        config_dir,
        &working_dir,
        &mut state,
        &mut session,
    ));
    println!("{CHAT_ENDED}");
    0
}
