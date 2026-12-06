//! 백그라운드 상태 타입. 3구분(대기·종료 코드 미상·실행 중)만 담는 데이터 타입.
//! 상태 표시 갱신은 `tools::background::list`(갱신은 `list/update`), 전환 판정은 `decision`이 맡음.

/// 백그라운드 명령 상태. `대기`·`종료(코드 미상)`·`실행 중` 셋만 씀.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackgroundState {
    /// 아직 안 끝남.
    Pending,

    /// 종료됐는데 종료 코드가 없음.
    EndedUnknown,

    /// 재확인에서 살아 있음.
    Running,
}

/// 백그라운드 등록 상태. 상태와 전이 이유를 함께 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackgroundEntry {
    /// 등록한 명령 문자열. 목록 표시 식별 재료.
    pub command: String,

    /// 현재 상태.
    pub state: BackgroundState,

    /// 이 상태를 고른 이유.
    pub reason: TransitionReason,

    /// 다음 점검 시각(유닉스 초). 등록 시점에 계산해 함께 넣음.
    pub check_at: u64,

    /// 직전 점검에서 읽은 출력 길이. 출력 증가 판단의 기준 값.
    pub last_output_chars: usize,
}

/// 전환 이유. 조건 3종과 되살림 둘만 옴.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionReason {
    /// 실행 기한을 넘길 것이 자명함.
    DeadlinePredicted,

    /// 사용자가 백그라운드를 명시함.
    Explicit,

    /// 사용자가 지시함.
    UserDirective,

    /// 재확인에서 살아 있음.
    Rechecked,
}

impl BackgroundEntry {
    /// 조건 3종 중 하나로 백그라운드 등록 만듦. 점검 시각과 출력 기준은 인자로 받음.
    pub const fn new(
        command: String,
        reason: TransitionReason,
        check_at: u64,
        last_output_chars: usize,
    ) -> Self {
        Self {
            command,
            state: BackgroundState::Pending,
            reason,
            check_at,
            last_output_chars,
        }
    }

    /// 점검 이후 갱신분. 출력이 늘어난 만큼만 기준 값을 올림.
    pub fn mark_grown(&mut self, output_chars: usize) {
        self.last_output_chars = self.last_output_chars.max(output_chars);
    }
}
