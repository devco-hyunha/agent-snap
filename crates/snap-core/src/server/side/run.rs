//! 사이드 채팅 모델 단발 실행. 사이드 스레드 컨텍스트만 읽어 모델을 한 번 돌림.
//! 메인 세션의 턴·큐·감사를 건드리지 않는 독립 대화 루프.

use std::path::Path;

use tokio_util::sync::CancellationToken;

use crate::config::types::Config;
use crate::config::types::Sampling;
use crate::llm::ChatMessage;
use crate::llm::ChatRequest;
use crate::llm::LlmClient;
use crate::llm::ReasoningEffort;
use crate::llm::StreamReceiver;
use crate::locale::server::SIDE_PREPARE_FAILED;
use crate::run::SessionMaterials;
use crate::run::prepare_async;
use crate::server::side::types::SideMessage;

/// 사이드 모델 단발 실행 재료. 모델 준비에 쓰는 경로와 설정만 담음.
pub struct SideRunMaterials<'a> {
    /// 세션 확인과 모델 준비 기준이 되는 프로젝트 폴더.
    pub project_dir: &'a Path,

    /// 프로그램 설정.
    pub config: &'a Config,

    /// 사용자 설정 폴더 경로.
    pub config_dir: &'a Path,
}

/// 사이드 채팅 실행 실패 이유. 값 대신 이유만 밝힘.
#[derive(Debug, thiserror::Error)]
pub enum SideRunError {
    /// 실행에 필요한 모델·클라이언트를 준비하지 못함.
    #[error("{SIDE_PREPARE_FAILED}")]
    PrepareFailed,
}

/// 사이드 스레드 대화만 싣고 모델을 한 번 돌림. 도구·감사·승인 없이 비동기 단발 호출.
pub async fn ask_side(
    materials: &SideRunMaterials<'_>,
    history: &[SideMessage],
    model: Option<&str>,
) -> Result<String, SideRunError> {
    let session = prepare_async(&SessionMaterials {
        config: materials.config,
        config_dir: materials.config_dir,
        working_dir: materials.project_dir,
        model,
        auto_approve: false,
    })
    .await
    .map_err(|_| SideRunError::PrepareFailed)?;
    let selected = session.model_config();
    let sampling = selected
        .sampling
        .or(materials.config.sampling)
        .unwrap_or(Sampling {
            temperature: None,
            top_p: None,
            max_tokens: None,
        });
    let request = ChatRequest {
        model_id: session.bundle().model_id.clone(),
        messages: messages_of(history),
        tools: Vec::new(),
        sampling,
        reasoning: selected
            .reasoning
            .as_deref()
            .and_then(ReasoningEffort::parse),
        extra: selected.extra.clone(),
    };
    let mut receiver = session
        .bundle()
        .client
        .open(&request, CancellationToken::new())
        .await
        .map_err(|_| SideRunError::PrepareFailed)?;
    let outcome = receiver.finish().map_err(|_| SideRunError::PrepareFailed)?;
    Ok(outcome.delta.content)
}

/// 저장된 사이드 메시지를 모델 채팅 요청 메시지 목록으로 바꿈.
fn messages_of(history: &[SideMessage]) -> Vec<ChatMessage> {
    history
        .iter()
        .map(|message| ChatMessage::new(&message.role, &message.content))
        .collect()
}
