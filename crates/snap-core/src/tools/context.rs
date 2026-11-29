//! 도구 컨텍스트 타입 자리. 실행에 주입하는 값의 필드만 담음.

use std::path::Path;

use crate::config::types::Config;
use crate::tools::approver::Approver;

/// 도구 실행에 주입하는 값. 작업 폴더·승인자·설정값.
///
/// 승인자는 구체 구현이 아니라 `Approver` 트레이트로만 받음.
pub struct ToolContext<'a> {
    /// 도구가 상대 경로를 푸는 기준 폴더.
    pub working_dir: &'a Path,

    /// 설정값. 02가 만든 설정 타입을 그대로 씀.
    pub config: &'a Config,

    /// 실행 확인자. 트레이트 객체로만 받음.
    pub approver: &'a dyn Approver,
}

impl<'a> ToolContext<'a> {
    /// 주입 값으로 컨텍스트를 묶음.
    pub const fn new(
        working_dir: &'a Path,
        config: &'a Config,
        approver: &'a dyn Approver,
    ) -> Self {
        Self {
            working_dir,
            config,
            approver,
        }
    }
}
