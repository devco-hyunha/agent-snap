//! 체크포인트 복원 라우트 요청·응답 타입 정의(로직 분리).

use serde::Deserialize;
use serde::Serialize;

/// 체크포인트 복원 요청 본문. 2플래그로 코드만·대화만·코드+대화 3모드를 표현.
#[derive(Deserialize)]
pub(super) struct CheckpointRestoreRequest {
    /// 작업 폴더 파일 스냅샷 되돌리기 여부.
    #[serde(default)]
    pub restore_code: bool,

    /// 대화 이력 되돌리기(마지막 턴 제거 + 프롬프트 복원) 여부.
    #[serde(default)]
    pub restore_conversation: bool,

    /// 선택 복원할 그림자 git 커밋 해시(생략 시 최신 커밋).
    #[serde(default)]
    pub commit: Option<String>,

    /// 되감기 대상 1-based 턴 순번(생략 시 마지막 턴만 제거).
    #[serde(default)]
    pub turn_index: Option<usize>,
}

/// 체크포인트 복원 응답 본문.
#[derive(Serialize)]
pub(super) struct CheckpointRestoreResponse {
    /// 파일 스냅샷 복원 성공 여부.
    pub code_restored: bool,

    /// 대화 이력 되돌리기 성공 여부.
    pub conversation_restored: bool,

    /// 되돌린 턴의 사용자 프롬프트(입력창 복원용).
    pub restored_prompt: Option<String>,
}

/// 체크포인트 타임라인 항목 요약.
#[derive(Serialize)]
pub(super) struct CheckpointEntrySummary {
    /// 1부터 시작하는 턴 순번.
    pub index: usize,

    /// 해당 턴의 사용자 프롬프트 미리보기.
    pub prompt_preview: String,

    /// 대응 그림자 git 커밋 해시(선택).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
}

/// 체크포인트 타임라인 목록 응답.
#[derive(Serialize)]
pub(super) struct CheckpointListResponse {
    /// 턴별 체크포인트 요약 목록.
    pub checkpoints: Vec<CheckpointEntrySummary>,
}

/// 체크포인트 턴별 Diff 미리보기 응답.
#[derive(Serialize)]
pub(super) struct CheckpointDiffResponse {
    /// 1-based 체크포인트 순번.
    pub index: usize,

    /// 그림자 Git 커밋과 현재 작업 트리 간 unified diff.
    pub diff: String,
}
