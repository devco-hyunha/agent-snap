//! 셸 스폰 결과 묶음. 자식 프로세스와 OS별 트리 묶음을 한 수명으로 함께 담는다.
//! Job Object 핸들(Windows)·프로세스 그룹(Linux)가 이 타입과 같은 수명을 갖는다.
//! 핸들 닫기는 OS별 트리 타입의 드롭 한곳에서만 한다. 이 타입은 닫기를 부르지 않는다.

use std::process::Child;

use crate::tools::spawn::Tree;
use crate::tools::spawn::error::SpawnError;

/// 셸 스폰 결과 묶음. 자식과 트리를 묶은 핸들을 함께 담는다.
pub(crate) struct Spawned {
    /// 스폰한 자식 프로세스.
    pub(crate) child: Child,

    /// 자식이 속한 프로세스 트리 묶음.
    pub(crate) tree: Tree,
}

impl Spawned {
    /// 자식과 트리를 한 묶음으로 합친다.
    pub(crate) fn new(child: Child, tree: Tree) -> Self {
        Self { child, tree }
    }

    /// 셸과 하위 트리를 함께 끝낸다. 기한 초과·중단 지점에서만 부름.
    /// 종료 실패는 원인을 그대로 돌려줌.
    pub(crate) fn kill_tree(&self) -> Result<(), SpawnError> {
        self.tree.kill()
    }
}
