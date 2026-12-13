//! snap 얇은 실행 파일. `snap run "<과제>" [--model <이름>] [--verify "<명령>"]` 인자를 받아 루프를 한 번 돌림.
//! 실행 로직은 `snap-core::run`이 맡고, 여기서는 파싱과 실행 조립만 맡음. 사람 문구는 로케일이 정본.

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
use snap_core::locale::run::SERVER_CONFIG_FAILED;
use snap_core::locale::run::SERVER_NOT_STARTED;

#[path = "args.rs"]
mod args;
#[path = "server_args.rs"]
mod server_args;

pub use args::RunArgs;
pub use args::parse_run_args;
pub use server_args::parse_server_args;

/// 프로그램 진입점. 인자를 파싱하고 `run`·`server` 서브명령만 처리.
fn main() {
    let argv: Vec<String> = env::args().skip(1).collect();
    if parse_server_args(&argv).is_some() {
        run_server();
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
    let working_dir = PathBuf::from(".");
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        eprintln!("{RUN_RUNTIME_BUILD_FAILED}");
        process::exit(1);
    };
    // 모델 선택 실패는 오류 문구와 함께 종료 코드 1.
    let outcome = match runtime.block_on(snap_core::run::run_once(
        &config,
        &parsed.task,
        parsed.model.as_deref(),
        &working_dir,
        &config_dir,
        parsed.auto_approve,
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

/// `server` 진입 골격. 설정을 읽고 서버 칸을 확인. 리스너는 다음 작업에서 붙임.
fn run_server() {
    let config_dir = config_dir();
    let config = match read_config(&config_dir) {
        Ok(config) => config,
        Err(_) => {
            eprintln!("{SERVER_CONFIG_FAILED}: {}", config_dir.display());
            process::exit(1);
        }
    };
    // 서버 수신 주소·포트·외부 바인딩 칸을 확인했음을 표시. 리스너 동작은 붙지 않음.
    println!(
        "{SERVER_NOT_STARTED}: {}:{}",
        config.server.bind_address, config.server.port
    );
    // 리스너를 켜는 동작은 다음 작업에서 붙이므로 아직 성공으로 끝냄.
}
