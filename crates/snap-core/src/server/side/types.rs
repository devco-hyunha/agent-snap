//! 사이드 채팅 데이터 타입. 요청·응답·저장 줄의 모양만 두고 로직은 두지 않음.

use serde::Deserialize;
use serde::Serialize;

/// 사이드 채팅 스레드의 메시지 한 건. 사이드 파일에 jsonl 한 줄로 저장됨.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SideMessage {
    /// 역할. `user` 또는 `assistant`만 씀.
    pub role: String,

    /// 본문 텍스트(가리기 후).
    pub content: String,

    /// 보낸 시각(유닉 초).
    pub at: u64,
}

/// 사이드 채팅 전송 요청 본문. 텍스트와 선택 모델 이름을 받음.
#[derive(Debug, Deserialize)]
pub struct SidePostBody {
    /// 사용자 메시지 문장.
    pub text: String,

    /// 선택 모델 이름. 생략하면 기본 모델 사용.
    #[serde(default)]
    pub model: Option<String>,
}

/// 사이드 채팅 라우트 처리 결과. 상태 코드와 응답 본문만 담음.
pub struct SideRouteOutcome {
    /// 응답 상태 코드.
    pub status: u16,

    /// 응답 본문. 거부이면 없음.
    pub body: Option<SideRouteBody>,
}

/// 사이드 채팅 라우트 응답 본문. 조회인지 전송인지 필드 이름으로 구분됨.
#[derive(serde::Serialize)]
#[serde(untagged)]
pub enum SideRouteBody {
    /// 조회 결과. 메시지 전체 목록.
    List(SideListResponseBody),

    /// 전송 결과. 새로 저장된 메시지.
    Posted(SidePostResponseBody),
}

/// 사이드 채팅 조회 응답 본문. 순서대로 쌓인 메시지 목록.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SideListResponseBody {
    /// 순서대로 쌓인 메시지 목록.
    pub messages: Vec<SideMessage>,
}

/// 사이드 채팅 전송 응답 본문. 새로 저장된 사용자·어시스턴트 메시지.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SidePostResponseBody {
    /// 새로 저장된 메시지(사용자 입력과 모델 응답).
    pub messages: Vec<SideMessage>,
}
