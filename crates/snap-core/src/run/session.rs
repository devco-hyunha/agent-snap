//! 세션 준비 창구. 모델 선택·클라이언트·등록 목록·승인자 조립을 코어 정본으로 맡음.
//! 단발 경로(`once`)와 대화형 루프가 같은 조립을 쓰고, 진입부(CLI)는 재료만 전달함. 세션은 클라이언트·등록 목록·백그라운드 목록을 소유하고, 수명은 호출부가 지킴.

use std::path::Path;

use crate::agent::AgentLoop;
use crate::config::read_credentials;
use crate::config::resolve_api_key;
use crate::config::types::Config;
use crate::config::types::ModelConfig;
use crate::llm::ClientBundle;
use crate::llm::HttpTransport;
use crate::llm::RetryClient;
use crate::llm::SystemRandomSource;
use crate::llm::assemble_client;
use crate::run::context::AsyncApproveAll;
use crate::run::context::AsyncRuleApprover;
use crate::run::context::RejectAll;
use crate::run::once_error::RunOnceError;
use crate::run::select::select_model;
use crate::run::toolset_mcp::build_session_registry;
use crate::run::toolset_mcp::build_session_registry_async;
use crate::tools::AsyncApprover;
use crate::tools::ToolContext;
use crate::tools::ToolRegistry;
use crate::tools::background::BackgroundList;

/// 전부 통과 승인자 상수 자리(값 없는 타입이라 상수 슬롯에서 그대로 씀).
static APPROVE_ALL: AsyncApproveAll = AsyncApproveAll;

/// 거부 승인자 상수 자리(동기 승인자 칸도 이 자리 참조를 씀).
static REJECT_ALL: RejectAll = RejectAll;

/// 세션 재료. 설정 값과 폴더 경로만 담고 로직은 두지 않음.
pub struct SessionMaterials<'a> {
    /// 프로그램 설정(모델 목록·HTTP 값 정본).
    pub config: &'a Config,

    /// 사용자 설정 폴더 경로. 자격 파일·규칙 파일을 여기서 읽음.
    pub config_dir: &'a Path,

    /// 도구 실행에 주입할 작업 폴더.
    pub working_dir: &'a Path,

    /// `--model` 뒤 모델 이름 원문. 없으면 첫 모델.
    pub model: Option<&'a str>,

    /// 참이면 전부 통과 승인자를, 거짓이면 규칙 테이블+거부 승인자를 씀.
    pub auto_approve: bool,
}

/// 준비된 세션. 클라이언트·등록 목록·백그라운드 목록 소유.
pub struct Session {
    /// 선택된 모델 표시 이름. 턴 끝 표시 재료로 씀.
    model_name: String,

    /// 선택된 모델 전체 설정. 루프·채팅 요청에 전 필드 전달용.
    model_config: ModelConfig,

    /// 재시도 래퍼가 감긴 클라이언트 묶음.
    bundle: ClientBundle,

    /// 도구 실행에 주입할 등록 목록.
    registry: ToolRegistry,

    /// 자동 승인 여부(승인자 고르는 기준).
    auto_approve: bool,

    /// 백그라운드 등록 목록. `agent`가 만드는 컨텍스트가 이 자리를 가리킴.
    background: BackgroundList,

    /// 세션 준비 때 만든 취소 토큰. 턴 실행이 함께 듣는 자리.
    cancel: tokio_util::sync::CancellationToken,
}

/// 재료로 세션 준비. 모델 선택 실패·자격 파일 실패는 오류로 드러냄.
/// 키는 자격 파일에 있을 때만 읽고 값은 어디에도 내지 않음. 도구 등록 목록은 정본(`toolset`)이 조립함.
pub fn prepare(materials: &SessionMaterials<'_>) -> Result<Session, RunOnceError> {
    let target = select_model(materials.config, materials.model)?;
    let key = resolve_api_key(
        read_credentials(materials.config_dir),
        &target.endpoint.name,
    )?;
    Ok(Session {
        model_name: target.model.name.clone(),
        model_config: target.model.clone(),
        bundle: assemble_client(&target, key, &materials.config.http),
        registry: build_session_registry(
            materials.config,
            materials.config_dir,
            materials.working_dir,
        ),
        auto_approve: materials.auto_approve,
        background: BackgroundList::new(),
        cancel: crate::run::cancel::cancel_token(),
    })
}

/// 재료로 세션 준비(비동기 경로). MCP 연결 시 `spawn_blocking`으로 Tokio 런타임 블로킹을 방지함.
pub async fn prepare_async(materials: &SessionMaterials<'_>) -> Result<Session, RunOnceError> {
    let target = select_model(materials.config, materials.model)?;
    let key = resolve_api_key(
        read_credentials(materials.config_dir),
        &target.endpoint.name,
    )?;
    let registry = build_session_registry_async(
        materials.config,
        materials.config_dir,
        materials.working_dir,
    )
    .await;
    Ok(Session {
        model_name: target.model.name.clone(),
        model_config: target.model.clone(),
        bundle: assemble_client(&target, key, &materials.config.http),
        registry,
        auto_approve: materials.auto_approve,
        background: BackgroundList::new(),
        cancel: crate::run::cancel::cancel_token(),
    })
}

impl Session {
    /// 선택된 모델의 표시 이름.
    #[must_use]
    pub fn model_name(&self) -> &str {
        &self.model_name
    }

    /// 선택된 모델 설정 정본.
    #[must_use]
    pub const fn model_config(&self) -> &ModelConfig {
        &self.model_config
    }

    /// 재시도 래퍼가 감긴 클라이언트 묶음을 읽음.
    #[must_use]
    pub const fn bundle(&self) -> &ClientBundle {
        &self.bundle
    }

    /// 도구 실행에 주입할 등록 목록을 읽음.
    #[must_use]
    pub const fn registry(&self) -> &ToolRegistry {
        &self.registry
    }

    /// 백그라운드 등록 목록을 읽음(상태 갱신 창구).
    #[must_use]
    pub const fn background(&self) -> &BackgroundList {
        &self.background
    }

    /// 세션 준비 토큰을 읽음(턴 실행이 함께 듣는 취소 자리).
    #[must_use]
    pub const fn cancel(&self) -> &tokio_util::sync::CancellationToken {
        &self.cancel
    }

    /// 준비 재료로 턴 실행 창구(에이전트 루프) 생성.
    /// 컨텍스트가 가리키는 경로·설정·규칙 승인자는 호출부가 수명을 지켜 넘김.
    pub fn agent<'a>(
        &'a self,
        working_dir: &'a Path,
        config_dir: &'a Path,
        config: &'a Config,
        rule_approver: &'a AsyncRuleApprover<'a>,
    ) -> AgentLoop<'a, RetryClient<HttpTransport, SystemRandomSource>> {
        self.agent_with_client(
            working_dir,
            config_dir,
            config,
            rule_approver,
            &self.bundle.client,
        )
    }

    /// 델타 표시 훅을 얹은 클라이언트로 턴 실행 창구 생성.
    /// 클라이언트는 호출부가 소유해 넘김(조각마다 훅을 한 번 부름). 대화형 스트림 표시 배선이 씀.
    pub fn agent_with_client<'a, C>(
        &'a self,
        working_dir: &'a Path,
        config_dir: &'a Path,
        config: &'a Config,
        rule_approver: &'a AsyncRuleApprover<'a>,
        client: &'a C,
    ) -> AgentLoop<'a, C>
    where
        C: crate::llm::LlmClient,
    {
        let async_approver: &dyn AsyncApprover = if self.auto_approve {
            &APPROVE_ALL
        } else {
            rule_approver
        };
        AgentLoop::new(
            client,
            &self.registry,
            ToolContext::with_async_approver(
                working_dir,
                config_dir,
                config,
                &REJECT_ALL,
                async_approver,
                self.cancel.clone(),
                &self.background,
            ),
        )
    }
}
