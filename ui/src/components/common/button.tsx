// 공통 버튼. 변형 클래스 정본을 여기서 관리해 각 화면의 긴 클래스 문자열을 없앤다.
import { Button as KobalteButton } from "@kobalte/core/button";
import type { ButtonProps } from "./button.types.ts";

// 크기·색 오버라이드 충돌을 피하려 정본에 포함하지 않는 속성(패딩·글자 크기·색)은 소비처가 전달한다.
const VARIANT_CLASS: Record<Exclude<ButtonProps["variant"], "toggle" | "listRow">, string> = {
  ghost: "text-xs text-ink hover:underline disabled:text-ink-muted",
  outline: "rounded border border-line px-2 py-0.5 text-xs text-ink",
  quiet: "shrink-0 whitespace-nowrap rounded px-1 text-xs text-ink-muted hover:text-ink",
  soft: "rounded border border-line px-2 py-1 text-xs text-ink",
  primary: "rounded border border-line px-3 py-2 text-sm text-ink disabled:opacity-50",
  chip: "rounded-[var(--radius-control)] border border-line bg-surface-raised px-2 py-0.5 text-[11px] hover:bg-line",
  approve:
    "rounded-[var(--radius-control)] border border-success/60 bg-success/20 px-3 py-1 text-xs font-medium text-ink focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-success",
  approveSession:
    "rounded-[var(--radius-control)] border border-info/60 bg-info/15 px-3 py-1 text-xs font-medium text-ink focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-info",
  approvePattern:
    "rounded-[var(--radius-control)] border border-line-strong bg-surface px-3 py-1 text-xs font-medium text-ink disabled:opacity-40 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent",
  deny: "rounded-[var(--radius-control)] border border-danger/60 bg-danger/20 px-3 py-1 text-xs font-medium text-ink focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-danger",
  paletteRow: "w-full rounded-none px-3 py-2 text-left text-sm text-ink",
};

// 토글·리스트 행 변형은 선택 여부에 따라 강조 클래스를 고른다.
const SELECTED_CLASS = (selected: boolean | undefined, variant: ButtonProps["variant"]): string => {
  if (variant === "listRow") {
    const base = "block min-w-0 flex-1 overflow-hidden truncate rounded-none px-2 py-1 text-left text-xs transition-colors";
    return selected ? `${base} bg-ink-soft text-surface` : `${base} text-ink hover:bg-line`;
  }
  return selected
    ? "rounded-[var(--radius-control)] border border-accent bg-accent text-ink"
    : "rounded-[var(--radius-control)] border border-line text-ink-soft";
};

export const Button = (props: ButtonProps) => (
  <KobalteButton
    type="button"
    class={`${props.variant === "toggle" || props.variant === "listRow" ? SELECTED_CLASS(props.selected, props.variant) : VARIANT_CLASS[props.variant]} ${props.class ?? ""}`}
    disabled={props.disabled}
    aria-label={props.ariaLabel}
    aria-expanded={props.ariaExpanded}
    title={props.title}
    onClick={props.onClick}
  >
    {props.children}
  </KobalteButton>
);