//! 지시 파일 색인 데이터 타입. 스캔 행·변경 판정만 담고 로직은 두지 않음.

use std::path::PathBuf;
use std::time::SystemTime;

use crate::locale::instruction_index::INDEX_OVER_LIMIT;

/// 조립 결과. 주입할 색인 텍스트와 초과 표시를 함께 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexAssemble {
    /// 주입할 색인 텍스트(행마다 한 줄). 스캔 결과가 비면 빈 문자열.
    pub text: String,

    /// 상한을 넘긴 행 수. 넘기지 않았으면 0.
    pub over_by: usize,
}

impl IndexAssemble {
    /// 상한 초과 표시 문구. 초과의 행이 없으면 없음.
    #[must_use]
    pub fn over_limit_notice(&self) -> Option<String> {
        (self.over_by > 0).then(|| INDEX_OVER_LIMIT.replace("{}", &self.over_by.to_string()))
    }
}

/// 한 지시 파일의 마지막 정상본과 마지막 확인 시각(유닉스 초).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LastGood {
    /// 마지막에 정상적으로 읽은 원문. 한 번도 성공한 적이 없으면 빈 문자열.
    pub text: String,

    /// 마지막 정상 읽기 성공 시각(유닉스 초). 한 번도 성공한 적이 없으면 0.
    pub seconds: u64,
}

impl LastGood {
    /// 아직 정상본이 없는 상태.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            text: String::new(),
            seconds: 0,
        }
    }

    /// 정상본이 있는지. 한 번도 성공한 적이 없으면 없음.
    #[must_use]
    pub const fn has_text(&self) -> bool {
        !self.text.is_empty()
    }
}

/// 스캔이 모은 지시 파일 행 하나. 경로·메타데이터만 담음(본문은 온디맨드, 3단계).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexEntry {
    /// 작업 폴더 기준 상대 경로.
    pub path: PathBuf,

    /// 파일 크기 바이트.
    pub bytes: u64,

    /// 마지막 수정 시각.
    pub modified: SystemTime,
}

/// 요청 경계 변경 판정 한 건. 바뀐 파일 경로와 바뀐 종류를 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexChange {
    /// 바뀐 파일 경로.
    pub path: PathBuf,

    /// 바뀐 종류.
    pub kind: ChangeKind,
}

/// 변경 종류. 새로 생김·삭제됨·내용 바뀜 셋으로만 가름.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    /// 스냅샷에 없던 파일이 새로 생김.
    Added,

    /// 스냅샷에 있던 파일이 사라짐.
    Removed,

    /// 파일은 있는데 수정 시각이나 내용 해시가 바뀜.
    Modified,
}
