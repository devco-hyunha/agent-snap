// 세션 목록 행의 실시간 상태 점 배지
import { Show } from "solid-js";
import type { SessionStatusDotProps } from "./session-status-dot.types.ts";

export const SessionStatusDot = (props: SessionStatusDotProps) => (
  <Show when={props.status !== "idle"}>
    <span
      class={`inline-block h-1.5 w-1.5 shrink-0 rounded-full ${
        props.status === "waiting_approval"
          ? "bg-warning"
          : props.status === "error"
            ? "bg-danger"
            : "animate-pulse bg-accent"
      }`}
      aria-label={props.status}
    />
  </Show>
);
