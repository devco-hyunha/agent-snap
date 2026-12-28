//! 메시지 기록 시작·첨부·이전 턴 이력 재주입 메서드.

use crate::agent::prompt::system_text;
use crate::agent::record::MessageRecord;
use crate::agent::types::Role;

impl MessageRecord {
    /// 규범·AGENTS.md·사용자 과제를 순서대로 쌓음.
    pub fn start(&mut self, norms: &str, project_rules: Option<&str>, task: &str) {
        self.start_with_attachments(norms, project_rules, task, None);
    }

    /// 규범·AGENTS.md·사용자 과제와 사용자 첨부를 순서대로 쌓음.
    /// 첨부는 검증해 조립한 이미지 블록 목록이며, 사용자 메시지 한 줄에만 붙임.
    pub fn start_with_attachments(
        &mut self,
        norms: &str,
        project_rules: Option<&str>,
        task: &str,
        attachments: Option<serde_json::Value>,
    ) {
        self.start_with_history(norms, project_rules, &[], task, attachments);
    }

    /// 규범·AGENTS.md·이전 턴 이력·현재 과제와 첨부를 순서대로 쌓음.
    pub fn start_with_history(
        &mut self,
        norms: &str,
        project_rules: Option<&str>,
        prior_turns: &[(String, String)],
        task: &str,
        attachments: Option<serde_json::Value>,
    ) {
        let system = system_text(norms, project_rules);
        self.add(Role::System, &system, &[]);
        for (input, output) in prior_turns {
            if !input.is_empty() {
                self.push_user(input, None);
            }
            if !output.is_empty() {
                self.push_assistant(output, &[]);
            }
        }
        self.push_user(task, attachments);
    }
}
