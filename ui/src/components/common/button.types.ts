// 공통 버튼이 받는 props. 변형(variant)으로 스타일을 고른다.
import type { JSX } from "@solidjs/web";

export type ButtonVariant =
  | "ghost"
  | "outline"
  | "toggle"
  | "quiet"
  | "soft"
  | "primary"
  | "chip"
  | "approve"
  | "approveSession"
  | "approvePattern"
  | "deny"
  | "listRow"
  | "paletteRow";

export interface ButtonProps {
  variant: ButtonVariant;
  onClick?: () => void;
  selected?: boolean;
  disabled?: boolean;
  ariaLabel?: string;
  ariaExpanded?: "true" | "false";
  title?: string;
  class?: string;
  children: JSX.Element;
}

export interface CollapseButtonProps {
  show: boolean;
  onToggle: () => void;
  class?: string;
}