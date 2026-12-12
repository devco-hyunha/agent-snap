//! 선언 파일 JSONC 파싱 시험. 정상 항목 옮김, 형식 오류 항목 건너뜀, 빈 파일 통과.

use snap_core::consts::mcp::MCP_APPROVAL_ALLOW_LIST;
use snap_core::consts::mcp::MCP_TRANSPORT_REMOTE;
use snap_core::consts::mcp::MCP_TRANSPORT_STDIO;
use snap_core::tools::mcp::decl_parse::parse_decls;

/// 정상 선언 두 개의 이름·전송·명령·주소 그대로 싣음.
#[test]
fn valid_declarations_carry_fields() {
    let text = r#"
    // 주석도 읽힘
    [
      { "name": "files", "transport": "stdio", "command": "mcp-files", "approval_mode": "ask_writes" },
      { "name": "search", "transport": "remote", "url": "http://127.0.0.1:8931/mcp", "approval_mode": "ask_all" }
    ]
    "#;
    let decls = parse_decls(text);
    assert_eq!(decls.len(), 2, "두 선언이 그대로 옮음");

    let files = &decls[0];
    assert_eq!(files.name, "files");
    assert_eq!(files.transport, MCP_TRANSPORT_STDIO);
    assert_eq!(files.command, "mcp-files");
    assert_eq!(files.approval_mode, "ask_writes");

    let search = &decls[1];
    assert_eq!(search.name, "search");
    assert_eq!(search.transport, MCP_TRANSPORT_REMOTE);
    assert_eq!(search.url, "http://127.0.0.1:8931/mcp");
    assert_eq!(search.approval_mode, "ask_all");
}

/// 모드 이름 없으면 기본 모드(허용 목록)로 둠.
#[test]
fn missing_mode_falls_back_to_allow_list() {
    let text = r#"[{ "name": "plain", "transport": "stdio", "command": "server" }]"#;
    let decls = parse_decls(text);
    assert_eq!(decls.len(), 1, "선언 하나는 옮음");
    assert_eq!(
        decls[0].approval_mode, MCP_APPROVAL_ALLOW_LIST,
        "기본 모드는 허용 목록"
    );
}

/// 이름 없음·전송 표 밖·명령 없음·주소 없음·형식 오류는 조용히 건너뜀.
#[test]
fn broken_entries_are_skipped() {
    let text = r#"
    [
      { "transport": "stdio", "command": "x" },
      { "name": "  ", "transport": "stdio", "command": "x" },
      { "name": "odd", "transport": "carrier-pigeon", "command": "x" },
      { "name": "nocommand", "transport": "stdio" },
      { "name": "noun", "transport": "remote" }
    ]
    "#;
    let decls = parse_decls(text);
    assert!(decls.is_empty(), "형식이 맞지 않는 항목은 전부 건너뜀");
}

/// 형식 오류 텍스트와 빈 텍스트는 빈 목록. 선언 없이 그냥 통과 관례.
#[test]
fn empty_or_broken_text_yields_empty_list() {
    assert!(parse_decls("").is_empty(), "빈 텍스트는 빈 목록");
    assert!(
        parse_decls("   \n ").is_empty(),
        "공백뿐인 텍스트는 빈 목록"
    );
    assert!(
        parse_decls("{ not json").is_empty(),
        "형식 오류 텍스트는 빈 목록"
    );
}
