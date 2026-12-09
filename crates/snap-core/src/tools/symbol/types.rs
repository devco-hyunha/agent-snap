//! 심볼 도구 타입 정의. 필드만 담는 구조체만 두고 로직 함수는 두지 않음.

/// 구문 트리 스캔에서 얻은 심볼 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SymbolHit {
    /// 심볼 이름.
    pub name: String,

    /// 심볼 종류 라벨. 함수·클래스처럼 쉬운 이름.
    pub kind: String,

    /// 시작 줄 번호.
    pub start_line: usize,

    /// 끝 줄 번호.
    pub end_line: usize,
}

/// 참조 지점 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReferenceHit {
    /// 참조가 있는 파일 경로 표시.
    pub path: String,

    /// 줄 번호.
    pub line: usize,

    /// 그 줄 본문.
    pub text: String,
}

/// 진단 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticHit {
    /// 줄 번호.
    pub line: usize,

    /// 시작 글자 번호.
    pub start_column: usize,

    /// 끝 글자 번호.
    pub end_column: usize,

    /// 심각도. 1=오류, 2=경고, 3=정보, 4=힌트.
    pub severity: u8,

    /// 진단 메시지.
    pub message: String,
}

/// 스캔 결과를 심볼 결과로 바꿈. 이름은 스캔 노드에서 이미 맞췄으므로 여기서는 위치만 담음.
impl From<crate::tools::symbol::parser::scan::DefinitionHit> for SymbolHit {
    fn from(hit: crate::tools::symbol::parser::scan::DefinitionHit) -> Self {
        Self {
            name: hit.name,
            kind: hit.kind,
            start_line: hit.start_line,
            end_line: hit.end_line,
        }
    }
}

/// 언어별 LSP 서버 기동 방법. 명령과 인자만 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ServerLaunch {
    /// 실행할 명령 이름.
    pub command: String,

    /// 명령 인자.
    pub args: Vec<String>,
}
