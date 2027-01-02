//! MCP 서버 선언 타입. 서버 이름·전송·명령·인자·환경변수·원격 헤더·공유 여부만 담는 데이터.

use std::collections::BTreeMap;

/// 서버 선언 한 덩어리. 커밋돼도 되는 정보만 담고 비밀 값은 자격 파일·환경 변수 참조로 분리.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpServerDecl {
    /// 등록 목록에 쓰는 서버 이름. 도구 이름 접두(`서버이름_*`)와 함께 쓰임.
    pub name: String,

    /// 전송 종류(`stdio`·`remote`).
    pub transport: String,

    /// stdio 전송의 서버 기동 명령. 원격이면 빈 문자열.
    pub command: String,

    /// stdio 전송 명령 인자 목록.
    pub args: Vec<String>,

    /// stdio 전송 추가 환경 변수(비비밀 설정 또는 참조).
    pub env: BTreeMap<String, String>,

    /// 원격 전송의 서버 주소. stdio이면 빈 문자열.
    pub url: String,

    /// 원격 HTTP 전송 추가 헤더(공유 export 시 제외).
    pub headers: BTreeMap<String, String>,

    /// 서버별 승인 모드 이름. 표 밖 값은 기본 모드(허용 목록)로 둠.
    pub approval_mode: String,

    /// 프로젝트 `.snap/mcp.jsonc` 공유 내보내기 허용 여부.
    pub shareable: bool,
}
