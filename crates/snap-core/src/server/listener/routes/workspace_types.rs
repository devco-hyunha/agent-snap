//! 워크스페이스 조회·전환 요청·응답 타입 정의(로직 분리).

use serde::Deserialize;
use serde::Serialize;

/// 워크스페이스 요약 한 건.
#[derive(Clone, Serialize)]
pub(super) struct WorkspaceItem {
    /// 폴더 표시 이름(마지막 경로 조각).
    pub name: String,

    /// 서버에 등록된 작업 폴더 경로 문자열.
    pub root: String,
}

/// 워크스페이스 조회 응답 본문.
#[derive(Serialize)]
pub(super) struct WorkspaceResponse {
    /// 현재 활성 워크스페이스.
    pub current: WorkspaceItem,

    /// 허용된 워크스페이스 목록.
    pub allowed: Vec<WorkspaceItem>,
}

/// 워크스페이스 전환 요청 본문. 허용 목록에 있는 경로만 수락.
#[derive(Deserialize)]
pub(super) struct WorkspaceSwitchRequest {
    /// 전환할 허용 워크스페이스 경로.
    pub root: String,
}

/// 워크스페이스 허용 목록 등록 요청 본문. 존재하는 폴더 경로만 수락.
#[derive(Deserialize)]
pub(super) struct WorkspaceRegisterRequest {
    /// 등록할 프로젝트 폴더 경로.
    pub root: String,
}
