//! 대화형 루프 제품 연결부. 한 줄 입력을 읽고 코어 판정 부품에 이어 붙여
//! 입력→판정→루프→표시→지표 전순환을 돌린다. 코어 로직을 복사하지 않고 조립만 함.
//! 세션 준비(클라이언트·등록 목록)는 코어 정본(`run/session`)이 맡고 여기서는 재료만 전달.

use std::path::Path;

use snap_core::agent::LoopOutcome;
use snap_core::agent::chat::BusyStep;
use snap_core::agent::chat::ClassifiedInput;
use snap_core::agent::chat::DisplayKind;
use snap_core::agent::chat::InputVerdict;
use snap_core::agent::chat::LoopState;
use snap_core::agent::chat::RunOutcome;
use snap_core::agent::chat::SlashCommand;
use snap_core::agent::chat::TurnCancel;
use snap_core::agent::chat::TurnContext;
use snap_core::agent::chat::busy_step;
use snap_core::agent::chat::classify_input;
use snap_core::agent::chat::classify_line;
use snap_core::agent::chat::display_lines_of;
use snap_core::agent::chat::failed_text;
use snap_core::agent::chat::fill;
use snap_core::agent::chat::interactive::candidates;
use snap_core::agent::chat::run_command;
use snap_core::agent::chat::run_turn;
use snap_core::agent::chat::turn_end_display;
use snap_core::agent::chat::unknown_command_text;
use snap_core::agent::chat::watch_interrupt;
use snap_core::config::Config;
use snap_core::config::resolve_api_key;
use snap_core::locale::chat::CHAT_REASONING_MARK;
use snap_core::locale::interactive::CHAT_ENDED;
use snap_core::locale::interactive::CHAT_INPUT_PROMPT;
use snap_core::locale::interactive::CHAT_STARTED;
use snap_core::locale::interactive::CHAT_TURN_FAILED;
use snap_core::run::AsyncRuleApprover;
use snap_core::run::SessionMaterials;
use snap_core::run::build_request;
use snap_core::run::prepare;

/// 대화형 세션 실행. 시작 문구를 보여 주고 코어 부품 전순환을 돌린 뒤 종료 문구를 보여 줌.
/// 반환 값은 종료 코드: 정상 0, 런타임 생성 실패 1.
pub fn run_chat(parsed: &super::chat_args::ChatArgs, config: &Config, config_dir: &Path) -> i32 {
    println!("{CHAT_STARTED}");
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(_) => return 1,
    };
    let mut state = LoopState::new();
    runtime.block_on(loop_until_end(parsed, config, config_dir, &mut state));
    println!("{CHAT_ENDED}");
    0
}

/// 종료 판정(`InputVerdict::End`)이 날 때까지 한 줄씩 돌리는 순환.
/// 코어 입력 판정→응답 중 취급→턴 실행→표시→지표 순서로 부품을 잇기만 함.
async fn loop_until_end(
    parsed: &super::chat_args::ChatArgs,
    config: &Config,
    config_dir: &Path,
    state: &mut LoopState,
) {
    let working_dir = std::path::PathBuf::from(".");
    // 슬래시 실행에 쓸 취소 토큰. 매 커맨드 실행이 함께 듣는다.
    let cancel = tokio_util::sync::CancellationToken::new();
    // 규칙 테이블은 세션 재사용이 없어 매 턴 다시 읽지만, 승인자 수명 때문에
    // 순환 하나에 한 번만 읽고 그대로 둔다(파일 변경 반영은 다음 턴이 맡음).
    let Ok(rules) = snap_core::tools::load_rules(config_dir) else {
        return;
    };
    let rule_approver = AsyncRuleApprover::new(&rules, &snap_core::run::RejectAll);
    loop {
        // 매 줄 읽기 전에 입력 프롬프트는 로케일 키만 씀.
        print!("{CHAT_INPUT_PROMPT}");
        let Some(line) = read_line() else {
            // 입력 스트림 끝(EOF)도 종료로 봄.
            break;
        };
        // 종료 커맨드·빈 줄은 코어 입력 판정 부품이 먼저 가림.
        match classify_line(&line) {
            InputVerdict::End => break,
            InputVerdict::UserText => {
                // 응답 중이면 코어 취급 부품이 가름(조회 즉시·큐 대기·오타 표시).
                match busy_step(state, &line) {
                    BusyStep::Nothing => {
                        // 응답 중 표시를 세우고 턴을 돌린 뒤 내림(6번: busy 전이).
                        state.busy = true;
                        run_user_turn(
                            parsed,
                            config,
                            config_dir,
                            &working_dir,
                            state,
                            &rule_approver,
                        )
                        .await;
                        state.busy = false;
                    }
                    BusyStep::RunNow(command, notice) => {
                        // 조회성 커맨드: 안내 문구를 보여 주고 지금 실행함.
                        println!("{notice}");
                        run_shown(&command, config, config_dir, &working_dir, &cancel).await;
                    }
                    BusyStep::Queued(_count, notice) => {
                        // 변경성 커맨드: 코어 큐 부품에 넣고 대기 표시.
                        // 큐에 넣을 커맨드는 방금 입력 줄에서 코어 해석 부품을 다시 씀.
                        if let Some(command) = parse_command_of(&line) {
                            state.queue.push(command);
                        }
                        println!("{notice}");
                    }
                    BusyStep::Typo(notice) => println!("{notice}"),
                }
            }
            InputVerdict::Slash => {
                handle_slash(config, config_dir, &working_dir, state, &cancel).await;
            }
        }
    }
}

/// 사용자 텍스트 한 건을 코어 턴 실행 부품으로 돌리고 표시·지표를 남김.
/// 재시도·지표 기록은 코어 정본이 맡고 여기서는 재료 조립과 화면 출력만 함.
/// 클라이언트·등록 목록은 코어 세션 준비 정본이 조립함(단발 경로와 같은 창구).
async fn run_user_turn(
    parsed: &super::chat_args::ChatArgs,
    config: &Config,
    config_dir: &Path,
    working_dir: &Path,
    state: &mut LoopState,
    rule_approver: &AsyncRuleApprover<'_>,
) {
    // 코어 세션 준비 정본을 부름(클라이언트·등록 목록 조립은 여기 없다).
    let Ok(session) = prepare(&SessionMaterials {
        config,
        config_dir,
        working_dir,
        model: parsed.model.as_deref(),
        auto_approve: parsed.auto_approve,
    }) else {
        return;
    };
    let request = build_request("", working_dir);
    let cancel = TurnCancel::new();
    // 델타 표시 훅(4번): 조각마다 코어 표시 정본으로 나눠 바로 보여 줌.
    // 생각 조각은 구분 표시를 앞에 붙임(로케일 키만 씀).
    let client = session.bundle().client.clone().with_inner(
        session
            .bundle()
            .client
            .inner()
            .clone()
            .with_delta_hook(|chunk| {
                for line in display_lines_of(chunk) {
                    match line.kind {
                        DisplayKind::Content => print!("{}", line.text),
                        DisplayKind::Reasoning => {
                            println!("{}: {}", CHAT_REASONING_MARK, line.text);
                        }
                    }
                }
            }),
    );
    // 턴 실행 창구: 훅이 얹힌 클라이언트를 세션 창구에 재료로 전달함.
    let agent = session.agent_with_client(working_dir, config_dir, config, rule_approver, &client);
    // 시그널 감시(3번): 턴이 끝날 때까지 돌다가 감지되면 취소 토큰을 취소함.
    let interrupt = tokio::spawn(watch_interrupt(cancel.token().clone()));
    // 코어 턴 실행 부품: 지시 갱신→루프 호출→지표 기록 순서만 이음.
    let outcome = run_turn(
        state,
        &agent,
        &request,
        TurnContext {
            working_dir,
            instructions_enabled: false,
            session_override: None,
        },
        &cancel,
    )
    .await;
    // 감시 작업은 턴이 끝났으니 정리함(취소 토큰이 이미 취소라 바로 끝남).
    interrupt.abort();
    // 결과 표시: 실패는 로케일 키에 이유를 슬롯 채움, 정상은 최종 답 본문, 상한 도달은 표시 없음.
    match &outcome {
        LoopOutcome::Answered(answered) => println!("{}", answered.content),
        LoopOutcome::Failed { error, .. } => {
            println!("{}", fill(CHAT_TURN_FAILED, &[&error.to_string()]));
        }
        LoopOutcome::Unsupported { error, .. } => {
            println!("{}", fill(CHAT_TURN_FAILED, &[&error.to_string()]));
        }
        LoopOutcome::TurnLimit { .. } => {}
    }
    // 취소가 일어났으면 취소 표시 문구를 보여 줌(로케일 키만 씀).
    if cancel.is_cancelled() {
        println!("{}", cancel.notice());
    }
    // 턴 끝 표시: 상태 라인·지표 요약은 코어 정본이 창 한도·임계까지 채워 만듦.
    let display = turn_end_display(&outcome, session.model_name(), config, &state.metrics);
    if !display.status.is_empty() {
        println!("{}", display.status);
    }
    if !display.metric_notice.is_empty() {
        println!("{}", display.metric_notice);
    }
}

/// 슬래시 한 줄 처리: 코어 커맨드 실행 부품에 이어 붙이고 결과를 보여 줌.
/// 실행이 끝나면 대기 큐를 비우며 돌림(큐 보관은 코어 정본).
async fn handle_slash(
    config: &Config,
    config_dir: &Path,
    working_dir: &Path,
    state: &mut LoopState,
    cancel: &tokio_util::sync::CancellationToken,
) {
    let line = read_line().unwrap_or_default();
    match classify_input(&line) {
        ClassifiedInput::Command(command) => {
            run_shown(&command, config, config_dir, working_dir, cancel).await;
            // 대기 큐에 쌓인 커맨드도 이어서 돌림.
            while let Some(command) = state.queue.pop() {
                run_shown(&command, config, config_dir, working_dir, cancel).await;
            }
        }
        ClassifiedInput::Unknown { name } => {
            println!("{}", unknown_command_text(&name, &candidates()));
        }
        ClassifiedInput::UserText => {}
    }
}

/// 커맨드 하나를 실행하고 결과 종류별로 보여 줌. 실행 본문은 코어 정본이 맡음.
async fn run_shown(
    command: &SlashCommand,
    config: &Config,
    config_dir: &Path,
    working_dir: &Path,
    cancel: &tokio_util::sync::CancellationToken,
) {
    // 키는 자격 파일에 있을 때만 읽음. 값은 어디에도 내지 않음.
    let endpoint_name = config
        .endpoints
        .first()
        .map_or_else(String::new, |endpoint| endpoint.name.clone());
    let key = resolve_api_key(
        snap_core::config::read_credentials(config_dir),
        &endpoint_name,
    )
    .ok()
    .flatten();
    // 코어 커맨드 실행 부품에 이어 붙임(로직 복사 없음).
    match run_command(
        command,
        config,
        &config.http,
        key.as_ref(),
        working_dir,
        cancel,
    )
    .await
    {
        RunOutcome::ModelsListing(listing) => {
            for entry in &listing.configured {
                println!("{} / {}", entry.endpoint, entry.name);
            }
            for model in &listing.discovered {
                println!("{model}");
            }
        }
        RunOutcome::SessionListing(ids) => {
            for id in &ids {
                println!("{id}");
            }
        }
        RunOutcome::SessionSwitched(id) => println!("{id}"),
        RunOutcome::Compacted(notices) => {
            for notice in &notices {
                println!("{notice}");
            }
        }
        RunOutcome::NotRun => {}
        RunOutcome::Failed(_) => println!("{}", failed_text("")),
    }
}

/// 한 줄에서 코어 해석 부품으로 커맨드를 하나 뽑음. 커맨드가 아니면 없음.
fn parse_command_of(line: &str) -> Option<SlashCommand> {
    match classify_input(line) {
        ClassifiedInput::Command(command) => Some(command),
        _ => None,
    }
}

/// 표준 입력 한 줄을 읽음. 개행은 떼고 보내고, 스트림 끝이면 없음.
fn read_line() -> Option<String> {
    let mut line = String::new();
    match std::io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim_end_matches(['\r', '\n']).to_owned()),
    }
}
