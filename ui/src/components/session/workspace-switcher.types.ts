// 워크스페이스 전환기 컴포넌트 props 타입 정본.
import type { WorkspaceInfo } from "../../services/types.ts";

export interface WorkspaceSwitcherProps {
  readonly workspace: WorkspaceInfo;
  readonly onChanged: (next: WorkspaceInfo) => void;
}
