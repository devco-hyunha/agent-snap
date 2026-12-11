//! `execute` 한도 시험. 시간·메모리·스택 한도 초과 멈춤 확인.

use snap_core::locale::execute::EXECUTE_MEMORY_EXCEEDED;
use snap_core::locale::execute::EXECUTE_STACK_EXCEEDED;
use snap_core::locale::execute::EXECUTE_TIME_EXCEEDED;
use snap_core::tools::ScriptLimits;

use crate::materials;
use crate::materials::{run, run_with_limits, run_with_timeout};

#[tokio::test]
async fn script_runs_until_time_limit_and_stops() {
    let dir = materials::working_dir_with_file("note.txt", "hello\n");
    let registry = crate::tools::read_only_registry();
    let script = "var n = 0; while (true) { n = n + 1; } n;";

    let got = run_with_timeout(registry, dir.as_path(), script, 1).await;

    assert_eq!(
        got, EXECUTE_TIME_EXCEEDED,
        "loop script stops on time limit"
    );
}

#[tokio::test]
async fn stack_overflow_reports_stack_limit() {
    let dir = materials::working_dir_with_file("note.txt", "hello\n");
    let registry = crate::tools::read_only_registry();
    let script = "function f(n) { return f(n + 1) + 1; } f(0);";

    let got = run(registry, dir.as_path(), script).await;

    assert_eq!(
        got, EXECUTE_STACK_EXCEEDED,
        "deep recursion reports stack limit"
    );
}

#[tokio::test]
async fn memory_growth_reports_memory_limit() {
    let dir = materials::working_dir_with_file("note.txt", "hello\n");
    let registry = crate::tools::read_only_registry();
    let script = "var chunks = []; var s = \"0123456789\"; \
                  for (var i = 0; i < 1000000; i = i + 1) { \
                      chunks.push(s); s = s + \"0123456789\"; \
                      if (s.length > 2000) { s = \"0123456789\"; } \
                  } chunks.length;";

    let got = run_with_timeout(registry, dir.as_path(), script, 30).await;

    assert_eq!(
        got, EXECUTE_MEMORY_EXCEEDED,
        "memory growth reports memory limit: {got}"
    );
}

#[tokio::test]
async fn small_memory_limit_stops_memory_growth() {
    let dir = materials::working_dir_with_file("note.txt", "hello\n");
    let registry = crate::tools::read_only_registry();
    let limits = ScriptLimits {
        timeout_seconds: 10,
        memory_bytes: 1024 * 1024,
        stack_bytes: 256 * 1024,
    };
    let script = "var big = \"x\".repeat(4 * 1024 * 1024); big.length;";

    let got = run_with_limits(registry, dir.as_path(), script, limits);

    assert_eq!(
        got, EXECUTE_MEMORY_EXCEEDED,
        "1MiB memory limit stops memory growth: {got}"
    );
}

#[tokio::test]
async fn small_stack_limit_stops_deep_recursion() {
    let dir = materials::working_dir_with_file("note.txt", "hello\n");
    let registry = crate::tools::read_only_registry();
    let limits = ScriptLimits {
        timeout_seconds: 10,
        memory_bytes: 8 * 1024 * 1024,
        stack_bytes: 16 * 1024,
    };
    let script = "function f(n) { return f(n + 1) + 1; } f(0);";

    let got = run_with_limits(registry, dir.as_path(), script, limits);

    assert_eq!(
        got, EXECUTE_STACK_EXCEEDED,
        "16KiB stack limit stops deep recursion: {got}"
    );
}
