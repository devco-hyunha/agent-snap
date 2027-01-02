//! `execute` 조합·거부·수확 시험. 허용 4종 조합 1개 값, 허용 밖 거부, 최종 값 한 개.

use snap_core::locale::execute::EXECUTE_TOOL_DENIED;

use crate::materials;
use crate::materials::run;

#[tokio::test]
async fn allowed_four_tools_combine_into_one_value() {
    let dir = materials::working_dir_with_file("note.txt", "hello line\nsecond line\n");
    let registry = crate::tools::read_only_registry();
    let script = r#"
        var read = call("read_file", {path: "note.txt"});
        var hits = call("grep", {pattern: "second", path: ""});
        var names = call("glob", {pattern: "**/note.txt", path: ""});
        var listing = call("list_dir", {path: ""});
        var ok = read.length > 0 && hits.length > 0 && names.length > 0 && listing.length > 0;
        ok ? "combined-ok" : "combined-fail";
    "#;

    let got = run(registry, dir.as_path(), script).await;

    assert_eq!(
        got, "combined-ok",
        "four allowed tools combine into one value"
    );
}

#[tokio::test]
async fn writer_tool_is_denied_in_script() {
    let dir = materials::working_dir_with_file("note.txt", "hello\n");
    let registry = crate::tools::registry_with_writer();
    // 쓰기 도구는 허용 목록에 포함되되 승인 게이트를 거침(승인자 없으면 거부).
    let script = r#"call("write_file", {path: "note.txt", content: "x"})"#;
    let got = run(registry, dir.as_path(), script).await;
    assert!(
        got.contains("승인되지 않았습니다"),
        "writer tool goes through approval gate in script: {got}"
    );

    // 허용 목록 밖 도구는 여전히 허용 목록 거부.
    let unknown_script = r#"call("nonexistent_tool", {})"#;
    let unknown_got = run(
        crate::tools::read_only_registry(),
        dir.as_path(),
        unknown_script,
    )
    .await;
    assert!(
        unknown_got.contains(EXECUTE_TOOL_DENIED.as_str()),
        "unknown tool is denied by allowlist: {unknown_got}"
    );
}

#[tokio::test]
async fn script_harvests_only_final_value() {
    let dir = materials::working_dir_with_file("note.txt", "hello\n");
    let registry = crate::tools::read_only_registry();
    let script = "var first = call(\"read_file\", {path: \"note.txt\"}); first; \"only-this\";";

    let got = run(registry, dir.as_path(), script).await;

    assert_eq!(got, "only-this", "only the final value is harvested");
}
