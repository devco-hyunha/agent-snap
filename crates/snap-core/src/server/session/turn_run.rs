//! 턴 실실행 조립. 이전 턴 복원·큐/첨부 결합·루프 실행·세션 저장·자동 제목 기록을 맡음.

use serde_json::Value;

use crate::agent::PromptFreezeBoard;
use crate::server::listener::routes::compact::take_compacted_turns;
use crate::server::session::context_files::prepend_context_files;
use crate::server::session::queued_prompt::join_queued;
use crate::server::session::turn_attachment::image_blocks;
use crate::server::session::turn_attachment::split_attachments;
use crate::server::session::turn_body_types::TurnRequestBody;
use crate::server::session::turn_run_loop::run_loop;
use crate::server::session::turn_run_metrics::answer_text;
use crate::server::session::turn_run_metrics::cached_tokens;
use crate::server::session::turn_run_metrics::completion_tokens;
use crate::server::session::turn_run_metrics::model_id;
use crate::server::session::turn_run_metrics::now_seconds;
use crate::server::session::turn_run_metrics::outcome_usage_known;
pub use crate::server::session::turn_run_metrics::with_attachment_notice;
pub use crate::server::session::turn_run_types::TurnRunError;
pub use crate::server::session::turn_run_types::TurnRunMaterials;
use crate::server::stream::live_contract::LiveEvent;
use crate::session::StoredTurn;
use crate::session::append_turn;
use crate::session::auto_title_from_input;
use crate::session::estimate_prompt_tokens;
use crate::session::read_session_name;
use crate::session::redact_text;
use crate::session::resume_session;
use crate::session::write_session_name;

/// 턴 하나를 실제로 돌리고 세션 파일에 저장함. 저장된 턴 기록을 돌려줌.
pub async fn run_and_store_turn(
    materials: &TurnRunMaterials<'_>,
    session_id: &str,
    body: &TurnRequestBody,
) -> Result<StoredTurn, TurnRunError> {
    run_and_store_turn_with_prompts(materials, session_id, body, None).await
}

/// 세션별 프롬프트 동결 보드를 받아 턴을 실행하고 세션 파일에 저장함.
pub async fn run_and_store_turn_with_prompts(
    materials: &TurnRunMaterials<'_>,
    session_id: &str,
    body: &TurnRequestBody,
    prompts: Option<&PromptFreezeBoard>,
) -> Result<StoredTurn, TurnRunError> {
    let resumed = resume_session(materials.working_dir, session_id)
        .map_err(|_| TurnRunError::PrepareFailed)?;
    let selected_pricing = crate::run::select_model(materials.config, body.model.as_deref())
        .map(|t| crate::session::pricing_of(t.model))
        .unwrap_or_default();
    let cost_summary = crate::session::summarize_session_cost(
        &resumed.turns,
        selected_pricing,
        materials.config.agent.max_cost,
    );
    if cost_summary.over_budget {
        return Err(TurnRunError::BudgetExceeded);
    }
    let index = resumed.turns.len() as u64 + 1;
    let prior_turns: Vec<(String, String)> =
        take_compacted_turns(session_id).unwrap_or_else(|| {
            resumed
                .turns
                .into_iter()
                .map(|turn| (turn.input, turn.output))
                .collect()
        });
    let started_at = now_seconds();
    let queued = materials.queues.drain(session_id);
    let task = join_queued(&body.prompt, &queued);
    let split = split_attachments(&body.attachments);
    materials.board.push(
        session_id,
        LiveEvent::UserMessage {
            text: redact_text(&body.prompt),
            client_id: body.client_id.clone(),
            attachment_count: split.accepted.len(),
        },
    );
    let attachments = image_blocks(&split.accepted).map(Value::Array);
    let task = prepend_context_files(materials.working_dir, &task, &body.context_files);
    let task = crate::server::session::context_inject::prepend_context_items(
        materials.working_dir,
        &task,
        &body.context_items,
    )
    .await;
    let task = with_attachment_notice(&task, &split.notice());
    let outcome = run_loop(
        materials,
        session_id,
        body,
        &task,
        attachments,
        prior_turns,
        prompts,
    )
    .await?;
    let ended_at = now_seconds();
    let turn = StoredTurn {
        index,
        started_at,
        ended_at,
        input: redact_text(&body.prompt),
        output: redact_text(&answer_text(&outcome)),
        completion_tokens: completion_tokens(&outcome),
        prompt_tokens: estimate_prompt_tokens(&[&body.prompt]),
        cached_tokens: cached_tokens(&outcome),
        tokens_estimated: !outcome_usage_known(&outcome),
        model: model_id(materials, body),
    };
    append_turn(materials.working_dir, session_id, &turn).map_err(|_| TurnRunError::StoreFailed)?;
    if index == 1
        && read_session_name(materials.working_dir, session_id).is_none()
        && let Some(title) = auto_title_from_input(&body.prompt)
    {
        let _ = write_session_name(materials.working_dir, session_id, &title);
    }
    Ok(turn)
}
