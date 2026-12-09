//! 언어별 LSP 서버 기동 방법 표. 명령과 인자만 담고 프로세스 실행은 맡지 않음.
//! 시험용 기동 명령 재정의 환경 변수 적용도 이 파일이 맡음.

use crate::tools::symbol::types::ServerLaunch;

/// 언어 이름으로 서버 기동 방법을 얻음. 표 밖 언어는 없음.
#[must_use]
pub fn launch_for(language: &str) -> Option<ServerLaunch> {
    match language {
        "rust" => Some(ServerLaunch {
            command: "rust-analyzer".to_owned(),
            args: Vec::new(),
        }),
        "python" => Some(ServerLaunch {
            command: "pyright-langserver".to_owned(),
            args: vec!["--stdio".to_owned()],
        }),
        "javascript" | "typescript" | "tsx" => Some(ServerLaunch {
            command: "typescript-language-server".to_owned(),
            args: vec!["--stdio".to_owned()],
        }),
        "c" | "cpp" => Some(ServerLaunch {
            command: "clangd".to_owned(),
            args: Vec::new(),
        }),
        "go" => Some(ServerLaunch {
            command: "gopls".to_owned(),
            args: Vec::new(),
        }),
        "java" => Some(ServerLaunch {
            command: "jdtls".to_owned(),
            args: Vec::new(),
        }),
        "php" => Some(ServerLaunch {
            command: "phpactor".to_owned(),
            args: vec!["language-server".to_owned()],
        }),
        "ruby" => Some(ServerLaunch {
            command: "ruby-lsp".to_owned(),
            args: Vec::new(),
        }),
        "lua" => Some(ServerLaunch {
            command: "lua-language-server".to_owned(),
            args: Vec::new(),
        }),
        "csharp" => Some(ServerLaunch {
            command: "csharp-ls".to_owned(),
            args: Vec::new(),
        }),
        "swift" => Some(ServerLaunch {
            command: "sourcekit-lsp".to_owned(),
            args: Vec::new(),
        }),
        _ => None,
    }
}
