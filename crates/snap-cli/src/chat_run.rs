//! 대화형 입력 순환. 한 줄을 읽고 코어 입력 판정 부품으로 나눠 순환을 돌림.
//! 턴 조립은 `chat_turn`, 커맨드 실행 표시는 `chat_command`가 맡고 여기서는 줄 읽기·분류·대기 큐만 맡음.

use std::path::Path;

use snap_core::agent::chat::BusyStep;
use snap_core::agent::chat::InputVerdict;
use snap_core::agent::chat::LoopState;
use snap_core::agent::chat::busy_step;
use snap_core::agent::chat::classify_line;
use snap_core::config::Config;
use snap_core::locale::interactive::CHAT_ENDED;
use snap_core::locale::interactive::CHAT_INPUT_PROMPT;
use snap_core::locale::interactive::CHAT_STARTED;
use snap_core::run::AsyncRuleApprover;

use super::chat_command::input::read_line;
use super::chat_command::shown::handle_slash;
use super::chat_command::shown::parse_command_of;
use super::chat_command::shown::run_shown;
use super::chat_turn::turn::assemble::run_user_turn;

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
    // 슬래시 실행에 쓸 취소 토큰. 매 커맨드 실행이 함께 듣는 손.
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
