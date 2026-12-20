//! 전략 데이터 타입. 교정 루프 요청·전략 결과·샘플링 조정 값·전략 종류 열거형만 담는 파일.

use crate::monitor::DetectionHit;

/// 교정 전략 종류 4종. 범위(이어 쓰기·재생성·샘플링·반복 지적)만 밝힘.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorrectionStrategy {
    /// 이어 쓰기: 깨끗한 지점까지 자르고 교정 지시를 붙여 이어 씀.
    Continuation,

    /// 재생성: 교정 지시를 붙여 다시 생성함.
    Regenerate,

    /// 샘플링 조정: 온도·반복 벌점을 조정해 다시 돌림.
    Sampling,

    /// 반복 지적: 반복 지적 메시지를 넣고 다시 돌림.
    RepetitionCritique,
}

/// 교정 루프가 전략에 넘기는 요청 하나. 감지 결과와 재시도 회차만 담음.
#[derive(Debug, Clone, PartialEq)]
pub struct CorrectionTask<'a> {
    /// 교정할 감지 결과. 원문 조각(`evidence`)이 1순위 입력.
    pub hit: &'a DetectionHit,

    /// 이번 교정 시도 회차(1부터 시작).
    pub attempt: u32,
}

/// 이어 쓰기 전략 결과. 잘린 본문·교정 지시·서버 미지원 여부를 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContinuationPlan {
    /// 깨끗한 지점까지 자른 원문 본문. 원문이 없으면 빈 값.
    pub prefix: String,

    /// 잘린 본문에 붙일 교정 지시.
    pub instruction: String,

    /// 서버가 이어 쓰기를 못 하는 감지 결과. 참이면 다른 전략으로 넘김.
    pub unsupported: bool,
}

/// 재생성 전략 결과. 다시 보내는 본문과 교정 지시를 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegeneratePlan {
    /// 감지 범주·근거 값으로 고른 교정 지시 문구.
    pub instruction: String,
}

/// 샘플링 조정 값. 온도·반복 벌점 조정만 담음.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SamplingAdjustment {
    /// 조정할 온도 배율. 1 미만이면 낮추기, 1보다 크면 올리기.
    pub temperature_factor: f64,

    /// 범주 온도 조정 뒤 더할 값. 올리기 방향일 때만 쓰임.
    pub temperature_bonus: f64,

    /// 반복 문구를 누르는 frequency/presence 벌점 강도. 0이면 벌점을 주지 않음.
    pub repetition_penalty: f64,
}
