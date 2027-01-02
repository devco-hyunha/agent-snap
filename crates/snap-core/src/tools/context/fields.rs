//! 도구 실행 컨텍스트 필드 정의.

use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU8;

use tokio_util::sync::CancellationToken;

use crate::config::types::Config;
use crate::monitor::StepMonitorContext;
use crate::tools::approval::Approver;
use crate::tools::approval::AsyncApprover;
use crate::tools::ask_user::QuestionList;
use crate::tools::background::BackgroundList;
use crate::tools::background::clock::Clock;
use crate::tools::checkpoint::CheckpointStore;
use crate::tools::tool_notice::ToolNotice;

/// 체크포인트 저장소 슬롯. 외부 주입 참조 또는 세션별 독립 소유 인스턴스를 감쌈.
pub(crate) enum CheckpointSlot<'a> {
    /// 테스트·상위가 주입한 저장소 참조.
    Borrowed(&'a CheckpointStore),

    /// 세션·컨텍스트별 독립 소유 저장소(전역 static 격리 제거).
    Owned(CheckpointStore),
}

impl std::ops::Deref for CheckpointSlot<'_> {
    type Target = CheckpointStore;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Borrowed(store) => store,
            Self::Owned(store) => store,
        }
    }
}

/// 도구 실행에 주입하는 값.
/// 승인자는 `Approver` 트레이트로만 받음.
pub struct ToolContext<'a> {
    /// 도구가 상대 경로를 푸는 기준 폴더.
    pub working_dir: &'a Path,

    /// 사용자 설정 폴더 경로.
    pub config_dir: &'a Path,

    /// 설정값.
    pub config: &'a Config,

    /// 실행 확인자. 생성자 계약 칸. 시험 컨텍스트가 주입으로 쓰고,
    /// run_command는 `async_approver`로 승인하므로 이 칸을 부르지 않음.
    pub approver: &'a dyn Approver,

    /// 비동기 승인자. 없으면 승인 대기는 기다리지 않고 `Missing`.
    pub async_approver: Option<&'a dyn AsyncApprover>,

    /// 루프 취소 토큰. 승인 대기와 실행이 함께 듣음.
    pub cancel: CancellationToken,

    /// 백그라운드 등록 목록. 상태 갱신 창구.
    pub background: &'a BackgroundList,

    /// 점검 시각 계산 시계. 시험은 트레이트 객체로 가짜 시계를 주입함.
    pub clock: &'a dyn Clock,

    /// 호출 단위 승인 표식. 같은 판의 다음 호출은 다시 승인자를 타야 함.
    pub(crate) approval_mark: AtomicBool,

    /// 훅 호출 단위 승인 표식. 콘솔 승인은 도구 쪽 표식만 소비하고,
    /// 훅 승인 여부는 이 칸이 따로 맡음(도구 승인과 훅 승인 표식 분리).
    pub(crate) hook_approval_mark: AtomicBool,

    /// 계획 모드 단계. 열려 있으면 쓰기·명령 도구 거부. 진입·해제는 `swap_plan_mode`.
    pub(crate) plan_mode: AtomicU8,

    /// 배치(비대화형) 질문 대기 목록. `ask_user`가 질문을 기록하는 한곳 정본.
    pub(crate) questions: &'a QuestionList,

    /// 체크포인트 커밋 목록. 파일 변화 전에 이전 상태를 기록하는 한곳 정본.
    pub(crate) checkpoints: CheckpointSlot<'a>,

    /// 감시-교정 상태. 턴마다 한 번 만들어 담고, 도구 왕복은 이 칸을 읽음.
    /// 감시가 도는 모드에서 감지 결과를 재요청·이벤트·상한과 이어 붙이는 데 씀. 빈 자리면 감시 조합만 사용.
    pub(crate) monitor_state: OnceLock<StepMonitorContext>,

    /// 도구 왕복 알림 채널. 세팅하지 않으면 빈 채널이라 알림이 나가지 않음(실행 동작 불변).
    pub(crate) tool_notice: ToolNotice,

    /// 턴 전체 수명을 유지하는 스텝 감시기(라운드별 리셋 방지).
    pub(crate) step_monitor: std::sync::Mutex<Option<crate::agent::step_watch::StepMonitor>>,

    /// 세션 식별자(LSP 세션 풀 격리·종료 정리 키).
    pub(crate) session_id: OnceLock<String>,
}
