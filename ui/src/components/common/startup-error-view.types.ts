// 기동 오류·초기 설정 온보딩 화면 props 타입 정본.
import type { StartupStatusInfo } from "../../services/types.ts";

export interface StartupErrorViewProps {
  readonly status: StartupStatusInfo;
  readonly retrying: boolean;
  readonly onRetry: () => void;
}
