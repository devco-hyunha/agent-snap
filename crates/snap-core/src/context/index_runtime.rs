//! 서버 턴 요청 경계용 지시 파일 색인 보드(2층 토글·mtime/해시 감지·압축 후 재주입).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use crate::agent::instruction_index::BodyRead;
use crate::agent::instruction_index::ReinjectCheck;
use crate::agent::instruction_index::SessionOverride;
use crate::agent::instruction_index::Snapshot;
use crate::agent::instruction_index::assemble_index;
use crate::agent::instruction_index::detect_changes;
use crate::agent::instruction_index::keep_last_good;
use crate::agent::instruction_index::needs_reinjection;
use crate::agent::instruction_index::resolve_toggle;
use crate::agent::instruction_index::scan_instructions;
use crate::context::index_runtime_types::IndexBoundarySync;
use crate::context::index_runtime_types::SessionIndexState;

/// 세션별 지시 파일 색인 2층 토글·감지·보존·재주입 보드.
#[derive(Default)]
pub struct InstructionIndexBoard {
    sessions: Mutex<HashMap<String, SessionIndexState>>,
}

impl InstructionIndexBoard {
    /// 빈 보드 생성.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 세션별 2층 토글 강제 값 설정.
    pub fn set_override(&self, session_id: &str, flag: SessionOverride) {
        if let Ok(mut map) = self.sessions.lock() {
            map.entry(session_id.to_owned()).or_default().override_flag = flag;
        }
    }

    /// 요청 경계에서 토글·mtime/해시 감지·보존·재주입 판정을 한 번에 실행.
    #[must_use]
    pub fn sync_boundary(
        &self,
        working_dir: &Path,
        session_id: &str,
        instructions_present: bool,
    ) -> IndexBoundarySync {
        let mut map = self
            .sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let state = map.entry(session_id.to_owned()).or_default();
        if !resolve_toggle(state.override_flag).enabled {
            return IndexBoundarySync {
                enabled: false,
                changes: Vec::new(),
                reinject_needed: false,
                index_text: None,
            };
        }
        let entries = scan_instructions(working_dir);
        let changes = state
            .snapshot
            .as_ref()
            .map_or_else(Vec::new, |prev| detect_changes(prev, &entries));
        state.snapshot = Some(Snapshot::from_scan(&entries));
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |span| span.as_secs());
        let assembled = assemble_index(&entries, now);
        let read = if assembled.text.is_empty() {
            BodyRead::Missing
        } else {
            BodyRead::Present {
                text: assembled.text,
            }
        };
        let (next_good, final_read) = keep_last_good(&state.last_good, &read, now);
        state.last_good = next_good;
        let index_text = match final_read {
            BodyRead::Present { text } if !text.is_empty() => Some(text),
            _ => None,
        };
        IndexBoundarySync {
            enabled: true,
            changes,
            reinject_needed: needs_reinjection(&ReinjectCheck {
                instructions_present,
            }),
            index_text,
        }
    }
}
