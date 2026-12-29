//! 도구 왕복 실시간 배선. 도구 실행 전·후 상세 정보(`call_id`·대상·오류·소요 시간·결과·diff)를
//! 실시간 보드와 감사 파일에 남김.

use std::sync::Arc;

use super::types::LiveTurnWiring;
use crate::agent::AgentLoop;
use crate::server::stream::live_contract::LiveEvent;
use crate::tools::ToolMoment;
use crate::tools::ToolNoticeDetail;

/// 도구 쓰기와 실행 끝 상세 정보를 실시간 자리에 쌓는 구독자를 컨텍스트에 심음.
pub fn attach_tool_notices<C>(
    agent: &AgentLoop<'_, C>,
    wiring: &LiveTurnWiring<'_>,
    session_id: &str,
) where
    C: crate::llm::LlmClient,
{
    let before = Arc::new({
        let board = Arc::clone(wiring.board);
        let audit = Arc::clone(wiring.audit);
        let session_id = session_id.to_owned();
        move |detail: &ToolNoticeDetail| {
            board.push(
                &session_id,
                LiveEvent::ToolCallDetailed {
                    call_id: detail.call_id.clone(),
                    name: detail.name.clone(),
                    target: detail.target.clone(),
                },
            );
            audit.record_tool(&detail.name);
        }
    });
    let after = Arc::new({
        let board = Arc::clone(wiring.board);
        let audit = Arc::clone(wiring.audit);
        let session_id = session_id.to_owned();
        move |detail: &ToolNoticeDetail| {
            board.push(
                &session_id,
                LiveEvent::ToolResultDetailed {
                    call_id: detail.call_id.clone(),
                    name: detail.name.clone(),
                    target: detail.target.clone(),
                    is_error: detail.is_error,
                    duration_ms: detail.duration_ms,
                    result: detail.result.clone(),
                    diff: detail.diff.clone(),
                },
            );
            audit.record_tool(&detail.name);
        }
    });
    agent
        .context()
        .tool_notice()
        .add_detail(ToolMoment::Before, before);
    agent
        .context()
        .tool_notice()
        .add_detail(ToolMoment::After, after);
}
