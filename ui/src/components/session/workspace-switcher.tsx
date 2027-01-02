// 좌측 패널 멀티 워크스페이스 선택·등록 UI(활성 턴 중 전환 차단 안내 포함).
import { For, Show, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { registerWorkspace, switchWorkspace } from "../../services/workspace.ts";
import { pickWorkspaceFolder } from "../../services/native.ts";
import { useToast } from "../../state/toast/toast.ts";
import type { WorkspaceSwitcherProps } from "./workspace-switcher.types.ts";

export const WorkspaceSwitcher = (props: WorkspaceSwitcherProps) => {
  const t = getLocale();
  const { showInfo, showError } = useToast();
  const [adding, setAdding] = createSignal(false);
  const [draftPath, setDraftPath] = createSignal("");
  const [busy, setBusy] = createSignal(false);

  const handleSelect = async (root: string): Promise<void> => {
    if (root === props.workspace.current.root || busy()) return;
    setBusy(true);
    try {
      const updated = await switchWorkspace(root);
      props.onChanged(updated);
      showInfo(t.WORKSPACE_SWITCHED);
    } catch (error) {
      const message = String(error).includes("409") ? t.WORKSPACE_SWITCH_BUSY : t.WORKSPACE_INVALID_PATH;
      showError(message);
    } finally {
      setBusy(false);
    }
  };

  const handleAddClick = async (): Promise<void> => {
    const picked = await pickWorkspaceFolder();
    if (picked) {
      setDraftPath(picked);
      await handleRegister();
      return;
    }
    setAdding((v) => !v);
  };

  const handleRegister = async (): Promise<void> => {
    const trimmed = draftPath().trim();
    if (!trimmed || busy()) return;
    setBusy(true);
    try {
      await registerWorkspace(trimmed);
      const switched = await switchWorkspace(trimmed);
      props.onChanged(switched);
      setDraftPath("");
      setAdding(false);
      showInfo(t.WORKSPACE_SWITCHED);
    } catch (error) {
      const message = String(error).includes("409") ? t.WORKSPACE_SWITCH_BUSY : t.WORKSPACE_INVALID_PATH;
      showError(message);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div class="flex shrink-0 flex-col gap-1 rounded-[var(--radius-control)] border border-line bg-surface-raised px-2 py-1 text-[11px]">
      <div class="flex items-center gap-1">
        <span class="shrink-0 text-ink-muted">{t.WORKSPACE_LABEL}:</span>
        <select
          aria-label={t.WORKSPACE_LABEL}
          class="min-w-0 flex-1 truncate bg-transparent text-ink outline-none"
          value={props.workspace.current.root}
          disabled={busy()}
          onChange={(e) => void handleSelect(e.currentTarget.value)}
        >
          <For each={props.workspace.allowed}>
            {(item) => (
              <option value={item.root} title={item.root}>
                {item.name}
              </option>
            )}
          </For>
        </select>
        <button
          type="button"
          class="shrink-0 rounded px-1 text-ink-soft hover:bg-surface hover:text-ink"
          onClick={() => void handleAddClick()}
        >
          +
        </button>
      </div>
      <Show when={adding()}>
        <div class="flex items-center gap-1">
          <input
            type="text"
            value={draftPath()}
            placeholder={t.WORKSPACE_ADD_PLACEHOLDER}
            class="min-w-0 flex-1 rounded border border-line bg-surface px-1.5 py-0.5 text-[11px] text-ink outline-none focus:border-accent"
            onInput={(e) => setDraftPath(e.currentTarget.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") void handleRegister();
            }}
          />
          <button
            type="button"
            disabled={busy()}
            class="shrink-0 rounded bg-accent px-1.5 py-0.5 text-[11px] text-white"
            onClick={() => void handleRegister()}
          >
            {t.WORKSPACE_ADD_BTN}
          </button>
        </div>
      </Show>
    </div>
  );
};
