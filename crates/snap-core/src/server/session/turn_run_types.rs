//! 턴 실실행 데이터 타입. 실패 이유와 실행 재료 묶음만 담음.

use std::path::Path;
use std::sync::Arc;

use crate::config::types::Config;
use crate::locale::server::TURN_PREPARE_FAILED;
use crate::locale::server::TURN_STORE_FAILED;
use crate::server::approval::ApprovalBoard;
use crate::server::session::InterruptBoard;
use crate::server::session::queue_board::QueueBoard;
use crate::server::session::types::TurnRouteMaterials;
use crate::server::stream::live_board::LiveBoard;

/// 턴 실행 실패 이유. 값 대신 이유만 밝힘.
#[derive(Debug, thiserror::Error)]
pub enum TurnRunError {
    /// 실행에 필요한 모델·클라이언트를 준비하지 못함.
    #[error("{TURN_PREPARE_FAILED}")]
    PrepareFailed,

    /// 턴 결과를 저장하지 못함.
    #[error("{TURN_STORE_FAILED}")]
    StoreFailed,

    /// 설정된 세션 비용 예산(`max_cost`)을 초과해 턴 실행을 차단함.
    #[error("세션 비용 예산 상한(max_cost)을 초과함")]
    BudgetExceeded,
}

/// 턴 실실행 재료. 실행에 쓰는 경로와 설정, 실시간 이벤트 자리를 담음.
pub struct TurnRunMaterials<'a> {
    /// 프로그램 설정.
    pub config: &'a Config,

    /// 사용자 설정 폴더 경로.
    pub config_dir: &'a Path,

    /// 도구 실행 기준 작업 폴더.
    pub working_dir: &'a Path,

    /// 실행 중 이벤트를 쌓을 자리. 실시간 스트림이 여기서 읽음.
    pub board: Arc<LiveBoard>,

    /// 확인 요청을 올릴 대기 목록. 요청 발생 알림을 여기에 닮.
    pub approval: Arc<ApprovalBoard>,

    /// 세션별 interrupt 표시 자리. 실행 중 멈춤 요청을 이 자리로 읽음.
    pub interrupts: Arc<InterruptBoard>,

    /// 세션별 중간 지시 큐 자리. 턴 끝에 앞부터 가져가 다음 턴 과제 앞에 붙임.
    pub queues: Arc<QueueBoard>,
}

impl<'a> TurnRunMaterials<'a> {
    /// 라우트 재료를 실행 재료로 옮김. 칸 이동은 이 한 곳에서만 함.
    #[must_use]
    pub fn from_route(materials: &TurnRouteMaterials<'a>) -> Self {
        Self {
            config: materials.config,
            config_dir: materials.config_dir,
            working_dir: materials.project_dir,
            board: Arc::clone(&materials.live),
            approval: Arc::clone(&materials.approval),
            interrupts: Arc::clone(&materials.interrupts),
            queues: Arc::clone(&materials.queues),
        }
    }
}
