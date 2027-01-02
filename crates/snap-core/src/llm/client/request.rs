//! 채팅 요청 타입. 본문 조립·강도 변환은 별도 파일.

use serde_json::Map;
use serde_json::Value;

use crate::config::types::Sampling;

/// 채팅 요청 하나. 클라이언트 트레이트가 받는 입력.
#[derive(Debug, Clone)]
pub struct ChatRequest {
    /// 서버에 보내는 모델 식별 값.
    pub model_id: String,

    /// 대화 메시지 순서대로.
    pub messages: Vec<ChatMessage>,

    /// 도구 정의 원문 JSON. 서버가 받는 그대로.
    pub tools: Vec<Value>,

    /// 샘플링 값. 없는 항목은 서버 기본.
    pub sampling: Sampling,

    /// 생각 강도. 없으면 관련 필드를 보내지 않음.
    pub reasoning: Option<ReasoningEffort>,

    /// 모델별 `extra` 원문. 본문 합치기는 별도 파일.
    pub extra: Option<Map<String, Value>>,
}

/// 어시스턴트 메시지에 싣는 OpenAI 표준 도구 호출 항목 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatToolCall {
    /// 도구 호출 식별자.
    pub id: String,

    /// 호출한 도구 이름.
    pub name: String,

    /// 인자 JSON 원문 문자열.
    pub arguments: String,
}

/// 대화 메시지 하나. 역할과 본문.
/// 첨부 칸은 멀티모달 이미지 블록 목록. 본문 조립만 이 칸을 읽음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    /// 메시지 역할. `system`·`user`·`assistant`·`tool`.
    pub role: String,

    /// 본문 텍스트.
    pub content: String,

    /// 이미지 콘텐츠 블록 목록. 없으면 본문 문자열만 보냄.
    pub attachments: Option<Value>,

    /// 어시스턴트 도구 호출 목록. OpenAI 정식 직렬화용.
    pub tool_calls: Option<Vec<ChatToolCall>>,

    /// 도구 결과 메시지의 호출 식별자. `role == "tool"`에 직렬화.
    pub tool_call_id: Option<String>,
}

impl ChatMessage {
    /// 역할·본문으로 메시지 만들기. 첨부·도구 호출은 없음.
    #[must_use]
    pub fn new(role: &str, content: &str) -> Self {
        Self {
            role: role.to_owned(),
            content: content.to_owned(),
            attachments: None,
            tool_calls: None,
            tool_call_id: None,
        }
    }
}

/// 생각 강도 값. 설정이 허용하는 네 값만.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReasoningEffort {
    /// 설정 값 `off`.
    Off,

    /// 설정 값 `low`.
    Low,

    /// 설정 값 `medium`.
    Medium,

    /// 설정 값 `high`.
    High,
}

impl ReasoningEffort {
    /// 설정 문자열을 생각 강도 값으로 변환. 알 수 없는 값은 None.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "off" => Some(Self::Off),
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "high" => Some(Self::High),
            _ => None,
        }
    }
}
