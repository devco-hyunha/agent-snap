//! 세션 로그 연결 시험 재료. 도구 호출 반복 감지 골격과 임시 세션 로그 경로. 언어 이탈 골격은 공용 재료 정본을 씀.

use std::path::PathBuf;

use snap_core::monitor::DetectionCategory;
use snap_core::monitor::DetectionHit;
use snap_core::monitor::DetectionSignal;

/// 도구 호출 반복 감지 결과 골격. 시험 재료.
pub(crate) fn tool_hit() -> DetectionHit {
    DetectionHit {
        category: DetectionCategory::ToolCallRepetition,
        signal: DetectionSignal::ToolCall {
            name: "read_file".to_owned(),
            arguments: "{\"path\":\"a.txt\"}".to_owned(),
            repeats: 3,
            streak_step: 0,
        },
        evidence: "{\"path\":\"a.txt\"}".to_owned(),
        rule: "tool_call_repeated".to_owned(),
        measured: None,
    }
}

/// 임시 폴더 안 세션 로그 파일 경로. 시험마다 새 이름으로 받음.
pub(crate) fn session_log_path(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("snap-session-log-{name}.jsonl"));
    let _ = std::fs::remove_file(&path);
    path
}
