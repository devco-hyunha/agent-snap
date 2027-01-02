//! snap 얇은 실행 파일. `snap run`·`snap chat`·`snap server`·`snap ui` 서브명령 처리.
//! 실행 로직은 `snap-core`가 맡고 여기서는 파싱과 진입 배선만 맡음. 사람 문구는 로케일이 정본.

use std::env;
use std::path::Path;
use std::path::PathBuf;
use std::process;
use std::time::Duration;

use snap_core::agent::LoopOutcome;
use snap_core::config::Config;
use snap_core::config::config_dir;
use snap_core::config::read_config;
use snap_core::locale::run::RUN_CONFIG_MISSING;
use snap_core::locale::run::RUN_RULES_READ_FAILED;
use snap_core::locale::run::RUN_RUNTIME_BUILD_FAILED;
use snap_core::locale::run::RUN_USAGE;

#[path = "args.rs"]
mod args;
#[cfg_attr(test, allow(dead_code))]
#[path = "chat_approver/mod.rs"]
pub mod chat_approver;
#[path = "chat_args.rs"]
mod chat_args;
#[cfg_attr(test, allow(dead_code))]
#[path = "chat_command/mod.rs"]
pub mod chat_command;
#[cfg_attr(test, allow(dead_code))]
#[path = "chat_loop.rs"]
mod chat_loop;
#[cfg_attr(test, allow(dead_code))]
#[path = "chat_monitor/mod.rs"]
pub mod chat_monitor;
#[cfg_attr(test, allow(dead_code))]
#[path = "chat_run.rs"]
mod chat_run;
#[cfg_attr(test, allow(dead_code))]
#[path = "chat_session/mod.rs"]
pub mod chat_session;
#[cfg_attr(test, allow(dead_code))]
#[path = "chat_turn/mod.rs"]
pub mod chat_turn;
#[path = "server_args.rs"]
mod server_args;
#[cfg_attr(test, allow(dead_code))]
#[path = "server_ignite.rs"]
mod server_ignite;
#[cfg_attr(test, allow(dead_code))]
#[path = "server_run.rs"]
mod server_run;
#[path = "ui_args.rs"]
mod ui_args;
#[cfg_attr(test, allow(dead_code))]
#[path = "ui_run.rs"]
mod ui_run;
#[path = "wiring_pass.rs"]
pub mod wiring_pass;

#[cfg_attr(test, allow(unused_imports))]
pub use args::RunArgs;
pub use args::parse_run_args;
pub use chat_args::parse_chat_args;
pub use server_args::parse_server_args;
pub use ui_args::parse_ui_args;

/// 프로그램 진입점. 인자를 파싱하고 `run`·`chat`·`server`·`ui` 서브명령을 처리.
fn main() {
    let argv: Vec<String> = env::args().skip(1).collect();
    if let Some(workspace) = parse_ui_args(&argv) {
        let code = ui_run::run_ui(workspace.as_deref());
        if code != 0 {
            process::exit(code);
        }
        return;
    }
    if parse_server_args(&argv).is_some() {
        server_run::run_server();
        return;
    }
    if let Some(parsed) = parse_chat_args(&argv) {
        // 대화형 진입: 설정을 읽고 코어 대화형 부품 전순환을 돌림.
        let config_dir = config_dir();
        let config = match read_config(&config_dir) {
            Ok(config) => config,
            Err(_) => {
                eprintln!("{RUN_CONFIG_MISSING}: {}", config_dir.display());
                process::exit(1);
            }
        };
        snap_core::locale::set_language_code(&config.language);
        let code = chat_run::run_chat(&parsed, &config, &config_dir);
        if code != 0 {
            process::exit(code);
        }
        return;
    }
    let Some(parsed) = parse_run_args(&argv) else {
        eprintln!("{RUN_USAGE}");
        process::exit(1);
    };
    let config_dir = config_dir();
    let config = match read_config(&config_dir) {
        Ok(config) => config,
        Err(_) => {
            eprintln!("{RUN_CONFIG_MISSING}: {}", config_dir.display());
            process::exit(1);
        }
    };
    snap_core::locale::set_language_code(&config.language);
    let working_dir = PathBuf::from(".");
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        eprintln!("{RUN_RUNTIME_BUILD_FAILED}");
        process::exit(1);
    };
    // 모델 선택 실패는 오류 문구와 함께 종료 코드 1.
    let plan_mode = if parsed.plan {
        snap_core::consts::plan_mode::PlanMode::On
    } else {
        snap_core::consts::plan_mode::PlanMode::Off
    };
    let outcome = match runtime.block_on(snap_core::run::run_once_with_plan(
        &config,
        &parsed.task,
        parsed.model.as_deref(),
        &working_dir,
        &config_dir,
        parsed.auto_approve,
        plan_mode,
    )) {
        Ok(outcome) => outcome,
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    };
    println!("{outcome:?}");
    // 루프가 정상적으로 끝난 뒤에만 검증 명령을 돌림.
    if let Some(command) = parsed.verify {
        run_verify(&command, &config, &config_dir, &working_dir);
    }
    // 루프 실패는 종료 코드로 구분함(스모크·자동화에서 실패를 종료 코드로 씀).
    if matches!(
        outcome,
        LoopOutcome::Failed { .. } | LoopOutcome::Unsupported { .. }
    ) {
        process::exit(1);
    }
}

/// 검증 명령 한 번 실행. 규칙 파일을 읽고 실행 결과를 표시한 뒤 실패면 종료 코드 1.
fn run_verify(command: &str, config: &Config, config_dir: &Path, working_dir: &Path) {
    let Ok(rules) = snap_core::tools::load_rules(config_dir) else {
        eprintln!("{RUN_RULES_READ_FAILED}: {}", config_dir.display());
        process::exit(1);
    };
    let deadline = Duration::from_secs(config.agent.run_command_deadline);
    let verdict = snap_core::run::run_verify(command, working_dir, &rules, deadline);
    println!("{}", verdict.output);
    if !verdict.success {
        process::exit(1);
    }
}
