//! MCP 서버 선언 타입. 서버 하나의 이름·전송·명령·주소·승인 모드만 담는 데이터.

/// 서버 선언 한 덩어리. 커밋돼도 되는 정보만 담고 키·토큰 같은 비밀 값은 넣지 않음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServerDecl {
    /// 등록 목록에 쓰는 서버 이름. 도구 이름 접두(`서버이름_*`)와 함께 쓰임.
    pub name: String,

    /// 전송 종류(`stdio`·`remote`).
    pub transport: String,

    /// stdio 전송의 서버 기동 명령. 원격이면 빈 문자열.
    pub command: String,

    /// 원격 전송의 서버 주소. stdio이면 빈 문자열.
    pub url: String,

    /// 서버별 승인 모드 이름. 표 밖 값은 기본 모드(허용 목록)로 둠.
    pub approval_mode: String,
}
