//! 도구 실행에 주입하는 컨텍스트.
//!
//! 승인 표식은 호출 단위 소비. 같은 판의 다음 호출은 표식 없이 다시 승인자를 탐.
//! 백그라운드 전환 등록은 백그라운드 목록(`tools::background`) 한 곳을 함께 씀.
//! 점검 시각 계산은 컨텍스트의 시계(`clock`) 한 곳을 함께 씀.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use tokio_util::sync::CancellationToken;

use crate::config::types::Config;
use crate::tools::approval::Approver;
use crate::tools::approval::AsyncApprover;
use crate::tools::background::BackgroundList;
use crate::tools::background::clock::Clock;
use crate::tools::background::clock::SystemClock;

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
    approval_mark: AtomicBool,
}

impl<'a> ToolContext<'a> {
    /// 주입 값으로 컨텍스트를 묶음. 비동기 승인자 없이 시작.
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
        }
    }

    /// 점검 시각 계정에 쓸 시계를 얹은 컨텍스트.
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
        }
    }

    /// 비동기 승인자를 얹은 컨텍스트.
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
        }
    }

    /// 승인 표식을 소비해 참이면 참을 돌려줌. 표식은 이 호출에서 사라짐.
    pub fn take_approval_mark(&self) -> bool {
        self.approval_mark.swap(false, Ordering::SeqCst)
    }

    /// 승인 표식을 참으로 세움. 확인 창구(04 콘솔)가 다음 호출 하나를 승인할 때 씀.
    pub fn set_approval_mark(&self) {
        self.approval_mark.store(true, Ordering::SeqCst);
    }

    /// 승인 표식을 제거함. 승인된 호출이 끝나면 다음 호출로 넘기지 않음.
    pub fn clear_approval_mark(&self) {
        self.approval_mark.store(false, Ordering::SeqCst);
    }

    /// 승인 표식이 살아 있는지만 봄.
    pub fn has_approval_mark(&self) -> bool {
        self.approval_mark.load(Ordering::SeqCst)
    }
}

/// 시계 미지정 시 쓰는 시스템 시계 상수 칸.
static SYSTEM_CLOCK: SystemClock = SystemClock;
