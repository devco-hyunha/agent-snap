//! 세션 라우트 요청·응답 본문 타입. HTTP 본문과 내부 자료 사이의 모양만 정의.

use serde::Deserialize;
use serde::Serialize;

use crate::locale::server::SESSION_BODY_FAILED;
use crate::locale::server::SESSION_NAME_MISSING;
use crate::locale::server::SESSION_PROJECT_MISSING;
use crate::session::StoredTurn;

/// 이어 가기 요청 본문. 프로젝트 폴더 경로 한 칸만 받음.
#[derive(Debug, Deserialize)]
pub struct ContinueBody {
    /// 세션이 속한 프로젝트 폴더 경로 문자열.
    pub project: String,
}

/// 지목 응답 본문. 세션 ID 한 칸.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AddressResponseBody {
    /// 지목이 확정된 세션 ID.
    pub session_id: String,
}

/// 이어 가기 응답 본문. 세션 ID·턴 목록·건너뛴 줄 이유·토큰 정보를 담음.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ContinueResponseBody {
    /// 이어 간 세션 ID.
    pub session_id: String,

    /// 마지막 턴까지 조립된 턴 목록.
    pub turns: Vec<StoredTurn>,

    /// 건너뛴 줄의 이유 목록.
    pub skipped_reasons: Vec<String>,

    /// 누적 프롬프트·응답 토큰 수(선택).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_tokens: Option<u64>,

    /// 현재 모델 컨텍스트 창 크기(선택).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_window: Option<u64>,
}

/// 세션 이름 변경 요청 본문. 이름 한 칸만 받음.
#[derive(Debug, Deserialize)]
pub struct RenameBody {
    /// 바꿀 이름.
    pub name: String,
}

/// 설정 쓰기 요청 본문. 큐 깊이·선택 언어·선택 도구 그룹·감시 모드를 받음.
#[derive(Debug, Deserialize)]
pub struct SettingsBody {
    /// 바꿀 큐 깊이.
    pub queue_depth: usize,

    /// 바꿀 언어 코드(선택, `ko` 또는 `en`).
    #[serde(default)]
    pub language: Option<String>,

    /// 심볼 도구 7종 활성화 여부(선택).
    #[serde(default)]
    pub enable_symbol_tools: Option<bool>,

    /// 웹 도구 3종 활성화 여부(선택).
    #[serde(default)]
    pub enable_web_tools: Option<bool>,

    /// `execute` 스크립트 도구 활성화 여부(선택).
    #[serde(default)]
    pub enable_execute_tool: Option<bool>,

    /// 감시 모드(`off`·`detect_only`·`correct`, 선택).
    #[serde(default)]
    pub monitor_mode: Option<String>,

    /// 장시간 작업 슬립 방지 옵트인(선택, 기본 꺼짐).
    #[serde(default)]
    pub prevent_sleep: Option<bool>,
}

/// 설정 읽기 응답 본문. 적용된 큐 깊이·언어·도구 토글·감시 모드.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SettingsResponseBody {
    /// 현재 큐 깊이.
    pub queue_depth: usize,

    /// 설정된 언어 코드(있는 경우만 직렬화해 기존 응답 호환 유지).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,

    /// 심볼 도구 7종 활성화 여부(있는 경우만 직렬화).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_symbol_tools: Option<bool>,

    /// 웹 도구 3종 활성화 여부(있는 경우만 직렬화).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_web_tools: Option<bool>,

    /// `execute` 스크립트 도구 활성화 여부(있는 경우만 직렬화).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_execute_tool: Option<bool>,

    /// 감시 모드(있는 경우만 직렬화).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monitor_mode: Option<String>,

    /// 슬립 방지 옵트인 설정 값(있는 경우만 직렬화).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prevent_sleep: Option<bool>,

    /// 현재 OS 환경의 슬립 방지 지원 여부.
    pub sleep_prevent_supported: bool,
}

/// 세션 이름 변경 응답 본문. 바꾼 이름 한 칸.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RenameResponseBody {
    /// 적용된 세션 이름.
    pub name: String,
}

/// 세션 목록의 항목 요약. 식별자·이름·최종 갱신 시각·실행 상태를 함께 담음.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SessionSummary {
    /// 세션 식별자.
    pub id: String,

    /// 사용자가 지정한 이름 또는 첫 턴 자동 제목. 미지정이면 없음.
    pub name: Option<String>,

    /// 세션 파일 마지막 수정 시각(UNIX 초, 선택).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<u64>,

    /// 세션 실행 상태(`idle`·`running`·`waiting_approval`·`error`, 선택).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// 세션 목록 조회 응답 본문. 하위 호환용 `session_ids`와 이름 포함 `sessions`를 함께 반환.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ListResponseBody {
    /// 프로젝트 폴더의 세션 ID 목록.
    pub session_ids: Vec<String>,

    /// 세션별 요약(식별자·이름) 목록.
    pub sessions: Vec<SessionSummary>,
}

/// 새 세션 생성 응답 본문. 세션 ID 한 칸.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CreateResponseBody {
    /// 새로 만든 세션 ID.
    pub session_id: String,
}

/// 턴 실행 응답 본문. 세션 ID·저장된 턴 한 건.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TurnResponseBody {
    /// 턴이 저장된 세션 ID.
    pub session_id: String,

    /// 실행이 끝나 저장한 턴 기록.
    pub turn: StoredTurn,
}

/// 본문 해석 실패 이유.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyError {
    /// 본문을 json으로 해석하지 못함.
    Unparsable,

    /// 프로젝트 폴더 경로가 비어 있음.
    EmptyProject,

    /// 세션 이름이 비어 있음.
    EmptyName,
}

impl std::fmt::Display for BodyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unparsable => write!(f, "{SESSION_BODY_FAILED}"),
            Self::EmptyProject => write!(f, "{SESSION_PROJECT_MISSING}"),
            Self::EmptyName => write!(f, "{SESSION_NAME_MISSING}"),
        }
    }
}

/// 표준 오류 구현. 문구는 로케일 상수만 씀.
impl std::error::Error for BodyError {}
