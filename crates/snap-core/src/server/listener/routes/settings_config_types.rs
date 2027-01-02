//! 설정 UI(모델·엔드포인트·API 키 마스킹·규칙) 요청·응답 타입 정의.

use serde::Deserialize;
use serde::Serialize;

/// 설정 조회 응답용 모델 요약.
#[derive(Debug, Serialize)]
pub struct SettingsModelSummary {
    /// 모델 표시 이름.
    pub name: String,
    /// 서버 모델 식별자.
    pub id: String,
    /// 컨텍스트 창 크기.
    pub context_window: u64,
}

/// 설정 조회 응답용 엔드포인트 요약(API 키 원문 절대 미포함).
#[derive(Debug, Serialize)]
pub struct SettingsEndpointSummary {
    /// 엔드포인트 이름.
    pub name: String,
    /// 서버 종류(`openai`·`ollama` 등).
    pub kind: String,
    /// 기본 URL.
    pub base_url: String,
    /// 자격 파일에 API 키가 등록됐는지 여부.
    pub has_key: bool,
    /// 등록된 키의 마스킹 표시(끝 일부만 표시, 원문 비노출).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_masked: Option<String>,
    /// 소속 모델 목록.
    pub models: Vec<SettingsModelSummary>,
}

/// `GET /settings/config` 응답 본문.
#[derive(Debug, Serialize)]
pub struct SettingsConfigResponse {
    /// 엔드포인트·모델·키 등록 여부 목록.
    pub endpoints: Vec<SettingsEndpointSummary>,
}

/// 엔드포인트 추가·수정 요청.
#[derive(Debug, Deserialize)]
pub struct EndpointUpsertRequest {
    /// 엔드포인트 이름.
    pub name: String,
    /// 서버 종류.
    pub kind: String,
    /// 기본 URL.
    pub base_url: String,
}

/// 엔드포인트 삭제 요청.
#[derive(Debug, Deserialize)]
pub struct EndpointDeleteRequest {
    /// 삭제할 엔드포인트 이름.
    pub name: String,
}

/// 모델 추가·수정 요청.
#[derive(Debug, Deserialize)]
pub struct ModelUpsertRequest {
    /// 소속 엔드포인트 이름.
    pub endpoint: String,
    /// 모델 표시 이름.
    pub name: String,
    /// 서버 모델 ID.
    pub id: String,
    /// 컨텍스트 창 크기(선택).
    #[serde(default)]
    pub context_window: Option<u64>,
}

/// 모델 삭제 요청.
#[derive(Debug, Deserialize)]
pub struct ModelDeleteRequest {
    /// 소속 엔드포인트 이름.
    pub endpoint: String,
    /// 삭제할 모델 이름.
    pub name: String,
}

/// API 키 저장 요청(비밀 값 보호를 위해 `Debug` 파생 제외).
#[derive(Deserialize)]
pub struct KeyPutRequest {
    /// 저장할 API 키 문자열.
    pub key: String,
}

/// 규칙 파일 항목.
#[derive(Debug, Serialize)]
pub struct RuleFileEntry {
    /// 프로젝트 기준 상대 경로.
    pub path: String,
    /// 마크다운 본문.
    pub content: String,
}

/// 규칙 파일 저장 요청.
#[derive(Debug, Deserialize)]
pub struct RuleSaveRequest {
    /// 저장할 규칙 파일 상대 경로(`AGENTS.md` 또는 `.snap/rules/*.md`).
    pub path: String,
    /// 저장할 본문 내용.
    pub content: String,
}
