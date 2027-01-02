// 기동 실패·초기 설정 누락 시 무음 종료 대신 원인과 설정 폴더를 안내하는 복구 화면.
import { Show } from "solid-js";
import { getLocale } from "../../constants/locale";
import type { StartupErrorViewProps } from "./startup-error-view.types.ts";

export const StartupErrorView = (props: StartupErrorViewProps) => {
  const t = getLocale();
  return (
    <div class="flex h-screen w-screen items-center justify-center bg-surface p-6 text-ink">
      <div class="flex w-full max-w-lg flex-col gap-3 rounded-lg border border-line bg-surface-raised p-6 shadow-lg">
        <h1 class="text-base font-semibold text-ink">{t.STARTUP_ERROR_TITLE}</h1>
        <p class="text-xs leading-relaxed text-ink-soft">{t.STARTUP_ERROR_DESC}</p>
        <Show when={props.status.error.length > 0}>
          <pre class="overflow-x-auto rounded border border-line bg-surface p-3 text-xs text-danger">
            {props.status.error}
          </pre>
        </Show>
        <Show when={props.status.config_dir.length > 0}>
          <div class="rounded border border-line bg-surface px-3 py-2 text-xs text-ink-soft">
            <span class="font-medium text-ink">{t.STARTUP_CONFIG_DIR}: </span>
            <span class="break-all font-mono">{props.status.config_dir}</span>
          </div>
        </Show>
        <div class="flex justify-end pt-1">
          <button
            type="button"
            disabled={props.retrying}
            class="rounded-[var(--radius-control)] bg-accent px-4 py-1.5 text-xs font-medium text-white disabled:opacity-50"
            onClick={() => props.onRetry()}
          >
            {props.retrying ? t.STARTUP_RETRYING : t.STARTUP_RETRY_BTN}
          </button>
        </div>
      </div>
    </div>
  );
};
