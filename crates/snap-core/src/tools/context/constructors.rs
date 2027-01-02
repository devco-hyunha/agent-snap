//! 도구 실행 컨텍스트 생성자 조합.
//! 주입 값 조합마다 생성자를 따로 둠.

use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU8;

use tokio_util::sync::CancellationToken;

use crate::config::types::Config;
use crate::consts::plan_mode::PlanMode;
use crate::tools::approval::Approver;
use crate::tools::approval::AsyncApprover;
use crate::tools::ask_user::QuestionList;
use crate::tools::background::BackgroundList;
use crate::tools::background::clock::Clock;
use crate::tools::background::clock::SystemClock;
use crate::tools::checkpoint::CheckpointStore;
use crate::tools::tool_notice::ToolNotice;

use super::fields::CheckpointSlot;
use super::fields::ToolContext;
use super::state::plan_mode_code;

/// 시계 미지정 시 쓰는 시스템 시계 상수 칸.
pub(super) static SYSTEM_CLOCK: SystemClock = SystemClock;

/// 질문 목록 미지정 시 쓰는 기본 대기 목록 상수 칸.
pub(super) static DEFAULT_QUESTIONS: QuestionList = QuestionList::new();

impl<'a> ToolContext<'a> {
    /// 주입 값으로 컨텍스트를 묶음. 비동기 승인자 없이 시작.
    /// 배치 질문 목록은 기본 목록 하나를 씀(주입은 `with_questions`).
    pub fn new(
        working_dir: &'a Path,
        config_dir: &'a Path,
        config: &'a Config,
        approver: &'a dyn Approver,
        cancel: CancellationToken,
        background: &'a BackgroundList,
    ) -> Self {
        Self {
            working_dir,
            config_dir,
            config,
            approver,
            async_approver: None,
            cancel,
            background,
            clock: &SYSTEM_CLOCK,
            approval_mark: AtomicBool::new(false),
            hook_approval_mark: AtomicBool::new(false),
            plan_mode: AtomicU8::new(plan_mode_code(PlanMode::Off)),
            questions: &DEFAULT_QUESTIONS,
            checkpoints: CheckpointSlot::Owned(CheckpointStore::new()),
            monitor_state: OnceLock::new(),
            tool_notice: ToolNotice::new(),
            step_monitor: std::sync::Mutex::new(None),
            session_id: OnceLock::new(),
        }
    }

    /// 점검 시각 계정에 쓸 시계를 얹은 컨텍스트. 배치 질문 목록은 기본 목록 하나.
    pub fn with_clock(
        working_dir: &'a Path,
        config_dir: &'a Path,
        config: &'a Config,
        approver: &'a dyn Approver,
        cancel: CancellationToken,
        background: &'a BackgroundList,
        clock: &'a dyn Clock,
    ) -> Self {
        Self {
            working_dir,
            config_dir,
            config,
            approver,
            async_approver: None,
            cancel,
            background,
            clock,
            approval_mark: AtomicBool::new(false),
            hook_approval_mark: AtomicBool::new(false),
            plan_mode: AtomicU8::new(plan_mode_code(PlanMode::Off)),
            questions: &DEFAULT_QUESTIONS,
            checkpoints: CheckpointSlot::Owned(CheckpointStore::new()),
            monitor_state: OnceLock::new(),
            tool_notice: ToolNotice::new(),
            step_monitor: std::sync::Mutex::new(None),
            session_id: OnceLock::new(),
        }
    }

    /// 비동기 승인자를 얹은 컨텍스트. 배치 질문 목록은 기본 목록 하나.
    pub fn with_async_approver(
        working_dir: &'a Path,
        config_dir: &'a Path,
        config: &'a Config,
        approver: &'a dyn Approver,
        async_approver: &'a dyn AsyncApprover,
        cancel: CancellationToken,
        background: &'a BackgroundList,
    ) -> Self {
        Self {
            working_dir,
            config_dir,
            config,
            approver,
            async_approver: Some(async_approver),
            cancel,
            background,
            clock: &SYSTEM_CLOCK,
            approval_mark: AtomicBool::new(false),
            hook_approval_mark: AtomicBool::new(false),
            plan_mode: AtomicU8::new(plan_mode_code(PlanMode::Off)),
            questions: &DEFAULT_QUESTIONS,
            checkpoints: CheckpointSlot::Owned(CheckpointStore::new()),
            monitor_state: OnceLock::new(),
            tool_notice: ToolNotice::new(),
            step_monitor: std::sync::Mutex::new(None),
            session_id: OnceLock::new(),
        }
    }

    /// 배치 질문 목록을 정해 얹은 컨텍스트. 시험이 목록을 정할 때 씀.
    #[allow(clippy::too_many_arguments)]
    pub fn with_questions(
        working_dir: &'a Path,
        config_dir: &'a Path,
        config: &'a Config,
        approver: &'a dyn Approver,
        cancel: CancellationToken,
        background: &'a BackgroundList,
        questions: &'a QuestionList,
    ) -> Self {
        Self {
            working_dir,
            config_dir,
            config,
            approver,
            async_approver: None,
            cancel,
            background,
            clock: &SYSTEM_CLOCK,
            approval_mark: AtomicBool::new(false),
            hook_approval_mark: AtomicBool::new(false),
            plan_mode: AtomicU8::new(plan_mode_code(PlanMode::Off)),
            questions,
            checkpoints: CheckpointSlot::Owned(CheckpointStore::new()),
            monitor_state: OnceLock::new(),
            tool_notice: ToolNotice::new(),
            step_monitor: std::sync::Mutex::new(None),
            session_id: OnceLock::new(),
        }
    }

    /// 체크포인트 목록을 정해 얹은 컨텍스트. 시험이 목록을 정할 때 씀.
    #[allow(clippy::too_many_arguments)]
    pub fn with_checkpoints(
        working_dir: &'a Path,
        config_dir: &'a Path,
        config: &'a Config,
        approver: &'a dyn Approver,
        cancel: CancellationToken,
        background: &'a BackgroundList,
        checkpoints: &'a CheckpointStore,
    ) -> Self {
        Self {
            working_dir,
            config_dir,
            config,
            approver,
            async_approver: None,
            cancel,
            background,
            clock: &SYSTEM_CLOCK,
            approval_mark: AtomicBool::new(false),
            hook_approval_mark: AtomicBool::new(false),
            plan_mode: AtomicU8::new(plan_mode_code(PlanMode::Off)),
            questions: &DEFAULT_QUESTIONS,
            checkpoints: CheckpointSlot::Borrowed(checkpoints),
            monitor_state: OnceLock::new(),
            tool_notice: ToolNotice::new(),
            step_monitor: std::sync::Mutex::new(None),
            session_id: OnceLock::new(),
        }
    }

    /// 체크포인트 목록과 비동기 승인자를 함께 정해 얹은 컨텍스트.
    #[allow(clippy::too_many_arguments)]
    pub fn with_async_approver_and_checkpoints(
        working_dir: &'a Path,
        config_dir: &'a Path,
        config: &'a Config,
        approver: &'a dyn Approver,
        async_approver: &'a dyn AsyncApprover,
        cancel: CancellationToken,
        background: &'a BackgroundList,
        checkpoints: &'a CheckpointStore,
    ) -> Self {
        Self {
            working_dir,
            config_dir,
            config,
            approver,
            async_approver: Some(async_approver),
            cancel,
            background,
            clock: &SYSTEM_CLOCK,
            approval_mark: AtomicBool::new(false),
            hook_approval_mark: AtomicBool::new(false),
            plan_mode: AtomicU8::new(plan_mode_code(PlanMode::Off)),
            questions: &DEFAULT_QUESTIONS,
            checkpoints: CheckpointSlot::Borrowed(checkpoints),
            monitor_state: OnceLock::new(),
            tool_notice: ToolNotice::new(),
            step_monitor: std::sync::Mutex::new(None),
            session_id: OnceLock::new(),
        }
    }

    /// 배치 질문 목록과 비동기 승인자를 함께 정해 얹은 컨텍스트.
    #[allow(clippy::too_many_arguments)]
    pub fn with_async_approver_and_questions(
        working_dir: &'a Path,
        config_dir: &'a Path,
        config: &'a Config,
        approver: &'a dyn Approver,
        async_approver: &'a dyn AsyncApprover,
        cancel: CancellationToken,
        background: &'a BackgroundList,
        questions: &'a QuestionList,
    ) -> Self {
        Self {
            working_dir,
            config_dir,
            config,
            approver,
            async_approver: Some(async_approver),
            cancel,
            background,
            clock: &SYSTEM_CLOCK,
            approval_mark: AtomicBool::new(false),
            hook_approval_mark: AtomicBool::new(false),
            plan_mode: AtomicU8::new(plan_mode_code(PlanMode::Off)),
            questions,
            checkpoints: CheckpointSlot::Owned(CheckpointStore::new()),
            monitor_state: OnceLock::new(),
            tool_notice: ToolNotice::new(),
            step_monitor: std::sync::Mutex::new(None),
            session_id: OnceLock::new(),
        }
    }
}
