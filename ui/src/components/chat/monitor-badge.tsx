// 감시·교정 이벤트 배지 카드. monitor_detected 이벤트를 범주·규칙 배지로 구분 표시.
import { getLocale } from "../../constants/locale";
import type { MonitorBadgeProps } from "./monitor-badge.types.ts";

export const MonitorBadge = (props: MonitorBadgeProps) => {
  const t = getLocale();
  return (
    <div
      class="flex flex-wrap items-center gap-2 rounded-[var(--radius-control)] border border-warning/40 bg-warning/10 px-2.5 py-1.5 text-xs text-ink"
      role="status"
    >
      <span class="rounded border border-warning/40 bg-warning/15 px-1.5 py-0.5 font-medium text-warning">
        {t.MONITOR_BADGE_LABEL}
      </span>
      <span class="font-mono text-ink-soft">{props.category || props.text}</span>
      {props.rule && <span class="text-ink-muted">({props.rule})</span>}
    </div>
  );
};
