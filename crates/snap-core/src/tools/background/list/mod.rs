//! 백그라운드 목록 모듈 골격. 잠금 구조·행 타입·선언·재수출만 맡음.
//! 등록·열람·상태 갱신 구현은 폴더 안 파일이 각각 맡음.
#![allow(unsafe_code)]

use std::sync::Mutex;

use crate::tools::background::state::BackgroundEntry;
use crate::tools::background::state::TransitionReason;

pub mod read;
pub mod register;
pub mod update;

/// 등록 순서대로 모인 항목과 세션. 인덱스는 등록 순서와 같은 값.
pub(crate) struct Row {
    /// 상태 표시 항목.
    pub entry: Option<BackgroundEntry>,

    /// 자식·트리 수명 묶음. 이 목록이 끝날 때까지 보유.
    pub session: Option<crate::tools::spawn::Spawned>,
}

/// 백그라운드 등록 목록. 스레드 사이에서 함께 쓰이므로 잠금 칸으로 감쌈.
#[derive(Default)]
pub struct BackgroundList {
    /// 등록 순서대로 모은 행.
    pub(crate) rows: Mutex<Vec<Row>>,
}

// 세션의 트리 핸들(Windows Job Object·Linux 프로세스 그룹)은 스레드 간 넘김이 허용된 값.
// 허용 범위는 좁게: 핸들 소유 파일(job·group)과 시그널 파일에 이어지는 재수출 경로만.
#[cfg(windows)]
unsafe impl Send for crate::tools::spawn::Tree {}
#[cfg(unix)]
unsafe impl Send for crate::tools::spawn::Tree {}
unsafe impl Send for BackgroundList {}

/// 점검 한 건이 항목에 남기는 갱신 내용.
pub struct EntryUpdate {
    /// 바꿀 상태.
    pub state: crate::tools::background::state::BackgroundState,

    /// 상태를 고른 이유.
    pub reason: TransitionReason,

    /// 다음 점검 시각(유닉스 초).
    pub check_at: u64,

    /// 이번 점검에서 본 출력 길이. 기준 값보다 작으면 기존 값 유지.
    pub output_chars: usize,
}
