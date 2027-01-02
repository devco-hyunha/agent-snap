//! 요청 경계 지시 색인 갱신 창구. 사용자 입력 수신 지점에서 지시 파일을 스캔해
//! 바뀐 파일만 다시 읽고 주입 텍스트를 만듦. 스캔·감지·보존 정본은 `instruction_index`이고 여기서는 부르는 순서만 맡음.
//! 재료 타입은 형제 파일 `connect_types`가 맡음.

use crate::agent::chat::instruction::connect_types::InstructionConnectOutcome;
use crate::agent::chat::instruction::connect_types::InstructionConnectState;
use crate::agent::chat::instruction::connect_types::LastGoodRow;
use crate::agent::chat::notice::fill;
use crate::agent::instruction_index::body::load_body;
use crate::agent::instruction_index::detect::detect_changes;
use crate::agent::instruction_index::preserve::keep_last_good;
use crate::agent::instruction_index::scan::scan_instructions;
use crate::agent::instruction_index::snapshot::Snapshot;
use crate::agent::memory::body::BodyRead;
use crate::locale::chat::CHAT_INSTRUCTION_CONNECT_ROW_MARK;

/// 지시 색인이 켜져 있을 때만 요청 경계에서 지시 파일을 갱신함.
/// 스캔 → 감지 → 바뀐 파일만 재읽기 → 실패 보존 → 주입 텍스트 조립 순서.
pub fn refresh_instructions(
    state: &mut InstructionConnectState,
    working_dir: &std::path::Path,
    toggle_enabled: bool,
    session_override: Option<bool>,
) -> InstructionConnectOutcome {
    // 토글이 꺼져 있으면 지시를 주입하지 않음(2층 토글의 파일·세션 층이 둘 다 꺼야 꺼짐).
    if !toggle_enabled {
        return InstructionConnectOutcome {
            text: String::new(),
            changed: 0,
            preserved: 0,
        };
    }
    let _ = session_override; // 세션 강제 토글은 `toggle_connect`가 판정해 `toggle_enabled`로 이미 반영됨.
    let now_seconds = now_seconds();
    // 1단계 스캔: 지시 파일 후보만 메타데이터 행으로 모음.
    let entries = scan_instructions(working_dir);
    // 요청 경계 감지: 스냅샷과 비교해 바뀐 파일만 가림.
    let changes = detect_changes(&state.snapshot, &entries);
    let changed_paths: Vec<String> = changes
        .iter()
        .filter(|change| change.kind != crate::agent::instruction_index::types::ChangeKind::Removed)
        .map(|change| change.path.to_string_lossy().into_owned())
        .collect();
    // 바뀐 파일만 재읽기 + 실패 시 마지막 정상본 보존.
    let mut lines = Vec::new();
    let mut preserved = 0;
    for path in &changed_paths {
        let read = load_body(std::path::Path::new(path));
        let row = row_for(&mut state.last_good, path);
        let (last_good, effective) = keep_last_good(&row.last_good, &read, now_seconds);
        row.last_good = last_good;
        match &effective {
            BodyRead::Present { text } => {
                lines.push(fill(CHAT_INSTRUCTION_CONNECT_ROW_MARK.as_str(), &[path]));
                lines.push(text.clone());
            }
            BodyRead::Failed => {
                // 읽기 실패: 마지막 정상본을 그대로 쓰고 보존 수를 세움.
                preserved += 1;
                if row.last_good.has_text() {
                    lines.push(fill(CHAT_INSTRUCTION_CONNECT_ROW_MARK.as_str(), &[path]));
                    lines.push(row.last_good.text.clone());
                }
            }
            BodyRead::Missing => {}
        }
    }
    // 스냅샷을 갱신해 다음 요청 경계 비교 기준으로 삼음.
    state.snapshot = Snapshot::from_scan(&entries);
    InstructionConnectOutcome {
        text: lines.join("\n"),
        changed: changed_paths.len(),
        preserved,
    }
}

/// 경로로 마지막 정상본 행을 찾음. 없으면 새로 만들어 붙임.
fn row_for<'a>(rows: &'a mut Vec<LastGoodRow>, path: &str) -> &'a mut LastGoodRow {
    if let Some(position) = rows.iter().position(|row| row.path == path) {
        return &mut rows[position];
    }
    rows.push(LastGoodRow {
        path: path.to_owned(),
        last_good: crate::agent::instruction_index::preserve::LastGood::empty(),
    });
    let position = rows.len() - 1;
    &mut rows[position]
}

/// 현재 시각(유닉스 초). 나이 표기와 같은 시계 기준.
fn now_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|span| span.as_secs())
        .unwrap_or(0)
}
