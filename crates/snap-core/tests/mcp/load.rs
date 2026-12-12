//! 선언 읽기 시험. 임시 설정 폴더에 선언 파일을 쓰고 읽어옴.
//! 파일 없음 통과, 빈 파일 통과, 읽은 선언의 파싱 결과 일치 확인.

use snap_core::tools::mcp::load::load_decls;
use snap_core::tools::mcp::load::servers_path;

/// 선언 파일 없으면 빈 목록. 선언 없이 그냥 통과.
#[allow(clippy::expect_used)]
#[test]
fn missing_file_yields_empty_list() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let decls = load_decls(temp.path());
    assert!(decls.is_empty(), "선언 파일 없으면 빈 목록");
}

/// 선언 파일 있으면 그대로 읽어옴. 주석 모드를 포함해 읽음.
#[allow(clippy::expect_used)]
#[test]
fn written_file_reads_back() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let path = servers_path(temp.path());
    std::fs::write(
        &path,
        r#"[{ "name": "notes", "transport": "stdio", "command": "mcp-notes" }]"#,
    )
    .expect("test writes decl file");

    let decls = load_decls(temp.path());
    assert_eq!(decls.len(), 1, "선언 하나를 읽어옴");
    assert_eq!(decls[0].name, "notes");
    assert_eq!(decls[0].command, "mcp-notes");
}

/// 빈 선언 파일은 빈 목록. 파싱 없이 그냥 통과.
#[allow(clippy::expect_used)]
#[test]
fn empty_file_yields_empty_list() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let path = servers_path(temp.path());
    std::fs::write(&path, "  \n").expect("test writes empty decl file");
    assert!(load_decls(temp.path()).is_empty(), "빈 파일은 빈 목록");
}
