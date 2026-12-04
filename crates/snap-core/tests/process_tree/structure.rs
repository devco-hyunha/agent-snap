//! `spawn/mod.rs` 구조 확인. OS 분기 골격이 선언·재수출만 맡는지 본다.
//!
//! `mod.rs`에 `#[cfg]` 본문 함수가 있으면 프로젝트 오버레이의 OS 분리 규칙 위반이다.

use crate::materials::src_dir;

#[test]
fn spawn_mod_has_no_cfg_body_functions() {
    let path = src_dir().join("tools").join("spawn").join("mod.rs");
    let text = std::fs::read_to_string(&path).expect("test reads spawn mod source");
    let body_lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("fn ") || line.starts_with("pub fn "))
        .collect();

    assert!(
        body_lines.is_empty(),
        "spawn mod.rs must only declare and re-export: {} {body_lines:?}",
        path.display()
    );
    assert!(
        text.contains("#[cfg(windows)]") && text.contains("#[cfg(unix)]"),
        "spawn mod.rs must keep the OS file split: {}",
        path.display()
    );
}
