// 공통 모달 셸 타입 정본.
import type { JSX } from "@solidjs/web";

export interface ModalShellProps {
  readonly open: boolean;
  readonly ariaLabel: string;
  readonly onClose: () => void;
  readonly align?: "center" | "top";
  readonly panelClass?: string;
  readonly children: JSX.Element;
}