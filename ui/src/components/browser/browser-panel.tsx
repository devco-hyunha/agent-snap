// 브라우저 탭 패널. iframe 최소형: 주소 입력과 페이지 표시, 차단은 표시 불가 안내.
import { Show } from "@solidjs/web";
import { createSignal, onCleanup } from "solid-js";
import { getLocale } from "../../constants/locale";
import { isImeKeyEvent } from "../shortcuts/input/is-ime-event.ts";
import { normalizeBrowserAddress, resolveBrowserView } from "./browser-view.ts";
import type { BrowserLoadState } from "../../types/browser.types";

// 로드 상한 시간(ms). 이 안에 load가 없으면 표시 불가로 판정한다.
const BROWSER_LOAD_TIMEOUT_MS = 8000;

/**
 * 브라우저 패널을 그린다. 주소 입력 후 iframe으로 페이지를 표시하고,
 * 로드 상한을 넘기면 표시 불가 안내를 보여준다.
 *
 * @returns 브라우저 패널
 */
export const BrowserPanel = () => {
  const t = getLocale();
  const [draft, setDraft] = createSignal("");
  const [submitted, setSubmitted] = createSignal("");
  const [loadState, setLoadState] = createSignal<BrowserLoadState>("idle");
  let timer: ReturnType<typeof setTimeout> | undefined;

  const clearTimer = (): void => {
    if (timer !== undefined) clearTimeout(timer);
    timer = undefined;
  };

  const handleGo = (): void => {
    const next = normalizeBrowserAddress(draft());
    if (next.length === 0) return;
    clearTimer();
    setSubmitted(next);
    setLoadState("loading");
    timer = setTimeout(() => setLoadState("timeout"), BROWSER_LOAD_TIMEOUT_MS);
  };

  const handleLoad = (): void => {
    clearTimer();
    setLoadState("loaded");
  };

  onCleanup(clearTimer);

  const view = (): ReturnType<typeof resolveBrowserView> => resolveBrowserView(submitted(), loadState());

  return (
    <div class="flex h-full min-h-0 flex-col gap-2" aria-label={t.ARIA_BROWSER_FRAME}>
      <div class="flex shrink-0 gap-1">
        <input
          class="min-w-0 flex-1 border border-line bg-surface px-1 text-xs text-ink"
          placeholder={t.BROWSER_PLACEHOLDER}
          value={draft()}
          aria-label={t.ARIA_BROWSER_ADDRESS}
          onInput={(e) => setDraft(e.currentTarget.value)}
          onKeyDown={(e) => { if (!isImeKeyEvent(e) && e.key === "Enter") handleGo(); }}
        />
        <button
          type="button"
          class="text-xs text-ink hover:underline"
          onClick={handleGo}
        >
          {t.BTN_BROWSER_GO}
        </button>
      </div>
      <p class="shrink-0 text-[11px] text-ink-muted">{t.BROWSER_NOTE}</p>
      <div class="min-h-0 flex-1 border border-line">
        <Show
          when={view() === "shown"}
          fallback={
            <p class="p-2 text-xs text-ink-muted">
              {view() === "blocked" ? t.BROWSER_BLOCKED : t.BROWSER_EMPTY}
            </p>
          }
        >
          <iframe
            class="h-full w-full"
            src={submitted()}
            title={t.ARIA_BROWSER_FRAME}
            onLoad={handleLoad}
          />
        </Show>
      </div>
    </div>
  );
};