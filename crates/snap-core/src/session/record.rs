//! 세션 파일에 남는 턴 기록 데이터 타입. 필드만 담고 직렬화 구현만 둠.

use serde::Deserialize;
use serde::Serialize;

/// 세션 jsonl 한 줄분 턴 기록.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredTurn {
    /// 턴 번호. 1부터 순서대로.
    pub index: u64,

    /// 시작 시각(유닉 초).
    pub started_at: u64,

    /// 끝 시각(유닉 초).
    pub ended_at: u64,

    /// 사용자 입력 본문(가리기 후).
    pub input: String,

    /// 어시스턴트 마지막 응답 본문(가리기 후).
    pub output: String,

    /// 생성 토큰 수. 서버가 사용량을 주지 않으면 추정.
    pub completion_tokens: u64,

    /// 입력(전송) 토큰 추정.
    pub prompt_tokens: u64,

    /// 캐시 적중 입력 토큰 수(미지원 시 0).
    #[serde(default)]
    pub cached_tokens: u64,

    /// 서버 사용량 여부. 참이면 서버 값, 거짓이면 추정.
    pub tokens_estimated: bool,

    /// 응답에 쓴 모델 이름.
    pub model: String,
}
