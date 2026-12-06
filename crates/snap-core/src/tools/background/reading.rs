//! 점검 세션 재확인 판독 타입. 종료 여부와 이번 읽기분 출력을 한 자리로 담음.
//! 읽기 로직은 `probe`가 맡고, 이 파일은 데이터 타입만 둠.

/// 재확인 한 번의 읽기 결과. 종료 코드와 이번 읽기분 표준 출력·오류.
pub struct SessionReading {
    /// 이번 읽기에서 본 종료 코드. 자식이 살아 있으면 없음.
    pub exit_code: Option<i32>,

    /// 이번 읽기로 늘어난 표준 출력.
    pub stdout: String,

    /// 이번 읽기로 늘어난 표준 오류.
    pub stderr: String,
}
