// 세션 상태 점 배지 props
import type { SessionRunStatus } from "../../state/session/types.ts";

export interface SessionStatusDotProps {
  readonly status: SessionRunStatus;
}
