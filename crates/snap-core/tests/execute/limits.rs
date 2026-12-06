//! `execute` 한도 시험. 시간·메모리·스택 한도 초과 멈춤 확인.

use std::path::Path;

use snap_core::locale::execute::EXECUTE_MEMORY_EXCEEDED;
use snap_core::locale::execute::EXECUTE_STACK_EXCEEDED;
use snap_core::locale::execute::EXECUTE_TIME_EXCEEDED;
use snap_core::tools::ScriptLimits;
use snap_core::tools::run_script;

use crate::materials;
use crate::materials::{run, run_with_timeout};

/// 인자로 받은 한도로 스크립트를 돌려 멈춤 사유 한 줄을 만드는 창구.
fn run_with_limits(
    registry: snap_core::tools::ToolRegistry,
    working_dir: &Path,
    script: &str,
    limits: ScriptLimits,
) -> String {
    let config = materials::config();
    let approver = materials::ApproveAll;
    let context = materials::context(working_dir, &config, &approver);
    match run_script(&registry, &context, limits, script) {
        (snap_core::tools::ScriptOutcome::Done { .. }, _) => String::new(),
        (snap_core::tools::ScriptOutcome::Stopped { reason }, _) => reason,
    }
}

#[test]
fn script_runs_until_time_limit_and_stops() {
    let dir = materials::working_dir_with_file("note.txt", "hello\n");
    let registry = crate::tools::read_only_registry();
    let script = "var n = 0; while (true) { n = n + 1; } n;";

    let got = run_with_timeout(registry, dir.as_path(), script, 1);

    assert_eq!(
        got, EXECUTE_TIME_EXCEEDED,
        "loop script stops on time limit"
    );
}

#[test]
fn stack_overflow_reports_stack_limit() {
    let dir = materials::working_dir_with_file("note.txt", "hello\n");
    let registry = crate::tools::read_only_registry();
    let script = "function f(n) { return f(n + 1) + 1; } f(0);";

    let got = run(registry, dir.as_path(), script);

    assert_eq!(
        got, EXECUTE_STACK_EXCEEDED,
        "deep recursion reports stack limit"
    );
}

#[test]
fn memory_growth_reports_memory_limit() {
    let dir = materials::working_dir_with_file("note.txt", "hello\n");
    let registry = crate::tools::read_only_registry();
    let script = "var chunks = []; var s = \"0123456789\"; \
                  for (var i = 0; i < 1000000; i = i + 1) { \
                      chunks.push(s); s = s + \"0123456789\"; \
                      if (s.length > 2000) { s = \"0123456789\"; } \
                  } chunks.length;";

    let got = run_with_timeout(registry, dir.as_path(), script, 30);

    assert_eq!(
        got, EXECUTE_MEMORY_EXCEEDED,
        "memory growth reports memory limit: {got}"
    );
}

#[test]
fn small_memory_limit_stops_memory_growth() {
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

#[test]
fn small_stack_limit_stops_deep_recursion() {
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
