//! 제약 레지스트리. 사용자 지시·승인·금지를 요약 파이프라인에서 분리해 따로 보존.
//! 요약기가 잃어도 레지스트리가 진본을 들고 있다가 압축 결과에 다시 붙임.

use crate::agent::types::Role;

/// 사용자 지시·승인·금지 한 건. 대화에서 찾은 원문 그대로 담음.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ConstraintEntry {
    /// 제약이 나온 메시지 인덱스. 원문 참조용(요약만 믿지 않고 여기로 되찾음).
    pub index: usize,

    /// 원문 한 줄. 경로·명령·오류 문자열은 원문 보존.
    pub text: String,
}

/// 대화 기록에서 제약 후보를 모음. 요약 파이프라인 밖에 두고 압축 뒤 재부착에 씀.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ConstraintRegistry {
    entries: Vec<ConstraintEntry>,
}

impl ConstraintRegistry {
    /// 빈 레지스트리.
    pub fn new() -> Self {
        Self::default()
    }

    /// 기록된 항목 수.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 비어 있는지.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 모은 항목 목록. 압축 결과 끝에 그대로 싣는 데 씀.
    #[must_use]
    pub fn entries(&self) -> &[ConstraintEntry] {
        &self.entries
    }

    /// 사용자 메시지에서 제약 후보를 찾아 레지스트리에 더함. 기존 항목은 다시 넣지 않음.
    /// 마커 목록은 로케일이 정본으로 넘겨준다(언어별 문구는 이 파일에 두지 않음).
    pub fn collect_from(
        &mut self,
        messages: &[crate::agent::types::RecordedMessage],
        markers: &[&str],
    ) {
        for (index, message) in messages.iter().enumerate() {
            if message.role != Role::User {
                continue;
            }
            for line in message.content.lines() {
                let trimmed = line.trim();
                if !looks_like_constraint(trimmed, markers) {
                    continue;
                }
                if self.entries.iter().any(|entry| entry.text == trimmed) {
                    continue;
                }
                self.entries.push(ConstraintEntry {
                    index,
                    text: trimmed.to_owned(),
                });
            }
        }
    }
}

/// 제약으로 볼 행인지. 로케일이 준 마커 중 하나라도 있는 행만 후보로 봄.
fn looks_like_constraint(line: &str, markers: &[&str]) -> bool {
    markers.iter().any(|marker| line.contains(marker))
}
