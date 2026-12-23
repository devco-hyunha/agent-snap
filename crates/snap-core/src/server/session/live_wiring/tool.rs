//! 도구 왕복 실시간 배선. 도구 쓰기·실행 끝을 실시간 자리에 쌓고 감사 파일에도 남긴다.
//! 델타 표시 훅은 도구 호출 조각을 싣지 않으므로 도구 이벤트는 이 채널(`tools::ToolNotice`)이 정본.

use std::sync::Arc;

use super::types::LiveTurnWiring;
use crate::agent::AgentLoop;
use crate::server::stream::live_contract::LiveEvent;
use crate::tools::ToolMoment;

/// 도구 쓰기와 실행 끝을 실시간 자리에 쌓는 구독자를 컨텍스트에 심음.
/// 도구 왕복은 감사 기록에도 남는다.
pub fn attach_tool_notices<C>(
    agent: &AgentLoop<'_, C>,
    wiring: &LiveTurnWiring<'_>,
    session_id: &str,
) where
    C: crate::llm::LlmClient,
{
    // 구독자는 턴 밖으로도 살 수 있으므로 세션 ID를 사본으로 옮겨 감(대여 대입은 수명을 넘지 않음).
    let before = Arc::new({
        let board = Arc::clone(wiring.board);
        let audit = Arc::clone(wiring.audit);
        let session_id = session_id.to_owned();
        move |name: &str| {
            board.push(
                &session_id,
                LiveEvent::ToolCall {
                    name: name.to_owned(),
                },
            );
            audit.record_tool(name);
        }
    });
    let after = Arc::new({
        let board = Arc::clone(wiring.board);
        let audit = Arc::clone(wiring.audit);
        let session_id = session_id.to_owned();
        move |name: &str| {
            board.push(
                &session_id,
                LiveEvent::ToolResult {
                    name: name.to_owned(),
                },
            );
            audit.record_tool(name);
        }
    });
    agent.context().add_tool_notice(ToolMoment::Before, before);
    agent.context().add_tool_notice(ToolMoment::After, after);
}
