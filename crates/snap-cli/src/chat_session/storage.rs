//! 세션 파일 열기·불러오기·턴 저장 보조.

use std::path::Path;

use snap_core::agent::LoopOutcome;
use snap_core::config::Config;
use snap_core::locale::chat::CHAT_RESUME_FAILED;
use snap_core::locale::chat::CHAT_SESSION_CREATE_FAILED;
use snap_core::session::StoredTurn;
use snap_core::session::address_session;
use snap_core::session::append_turn;
use snap_core::session::create_session_file;
use snap_core::session::estimate_prompt_tokens;
use snap_core::session::new_session_id;
use snap_core::session::redact_text;
use snap_core::session::resume_session;

use super::helpers::answer_text;
use super::helpers::completion_tokens;
use super::helpers::current_model_id;
use super::helpers::now_seconds;

/// 새 세션을 만들거나 지정 ID로 기존 세션을 불러옴.
pub(super) fn open_session_files(
    working_dir: &Path,
    resume: Option<&str>,
) -> Result<(String, Vec<(String, String)>), String> {
    match resume {
        Some(id) => load_existing_session(working_dir, id),
        None => {
            let id = new_session_id();
            create_session_file(working_dir, &id)
                .map_err(|_| CHAT_SESSION_CREATE_FAILED.to_owned())?;
            Ok((id, Vec::new()))
        }
    }
}

/// 기존 세션을 검증해 `(세션 ID, 이전 턴 목록)`을 읽음.
pub(super) fn load_existing_session(
    working_dir: &Path,
    id: &str,
) -> Result<(String, Vec<(String, String)>), String> {
    let addressed = address_session(working_dir, id).map_err(|_| CHAT_RESUME_FAILED.to_owned())?;
    let resumed = resume_session(working_dir, &addressed.session_id)
        .map_err(|_| CHAT_RESUME_FAILED.to_owned())?;
    let turns = resumed
        .turns
        .into_iter()
        .map(|turn| (turn.input, turn.output))
        .collect();
    Ok((addressed.session_id, turns))
}

/// 턴 결과 한 건을 세션 파일에 추가하고 가려진 `(입력, 응답)` 쌍을 반환함.
pub(super) fn persist_turn(
    working_dir: &Path,
    session_id: &str,
    index: u64,
    outcome: &LoopOutcome,
    user_input: &str,
    config: &Config,
    active_model: Option<&str>,
) -> Result<(String, String), String> {
    let input = redact_text(user_input);
    let output = redact_text(&answer_text(outcome));
    let now = now_seconds();
    let turn = StoredTurn {
        index,
        started_at: now,
        ended_at: now,
        input: input.clone(),
        output: output.clone(),
        completion_tokens: completion_tokens(outcome),
        prompt_tokens: estimate_prompt_tokens(&[user_input]),
        cached_tokens: match outcome {
            LoopOutcome::Answered(answer) => answer.cached_tokens.unwrap_or(0),
            _ => 0,
        },
        tokens_estimated: !matches!(outcome, LoopOutcome::Answered(_)),
        model: current_model_id(config, active_model),
    };
    append_turn(working_dir, session_id, &turn)
        .map_err(|_| CHAT_SESSION_CREATE_FAILED.to_owned())?;
    Ok((input, output))
}
