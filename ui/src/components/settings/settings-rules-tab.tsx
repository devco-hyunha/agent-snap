// 설정 모달: 프로젝트 규칙(`AGENTS.md`·`.snap/rules/*.md`) 조회·편집 탭.
import { For, Show, createEffect, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import {
  fetchSettingsRules,
  saveSettingsRule,
} from "../../services/settings-admin.ts";
import type { RuleFileItem } from "../../services/types.ts";
import { useToast } from "../../state/toast/toast.ts";
import { Button } from "../common/button";

export const SettingsRulesTab = () => {
  const t = getLocale();
  const toast = useToast();
  const [rules, setRules] = createSignal<readonly RuleFileItem[]>([]);
  const [selectedPath, setSelectedPath] = createSignal("AGENTS.md");
  const [content, setContent] = createSignal("");

  const reload = async () => {
    try {
      const list = await fetchSettingsRules();
      setRules(list);
      const found = list.find((r) => r.path === selectedPath()) ?? list[0];
      if (found) {
        setSelectedPath(found.path);
        setContent(found.content);
      }
    } catch {
      setRules([]);
    }
  };

  createEffect(() => {}, () => { void reload(); });

  const selectRule = (item: RuleFileItem) => {
    setSelectedPath(item.path);
    setContent(item.content);
  };

  const handleSave = async () => {
    try {
      await saveSettingsRule(selectedPath(), content());
      toast.showInfo(t.SETTINGS_SAVED);
      await reload();
    } catch {
      toast.showError(t.SETTINGS_SAVE_FAILED);
    }
  };

  return (
    <div class="flex flex-col gap-2 text-xs">
      <div class="flex flex-wrap gap-1">
        <For each={rules()}>
          {(rule) => (
            <button
              type="button"
              class={`rounded px-2 py-0.5 font-mono text-[11px] ${
                selectedPath() === rule.path ? "bg-accent text-white" : "bg-surface-raised text-ink-soft"
              }`}
              onClick={() => selectRule(rule)}
            >
              {rule.path}
            </button>
          )}
        </For>
      </div>
      <Show when={selectedPath().length > 0}>
        <textarea
          rows={10}
          value={content()}
          class="w-full rounded border border-line bg-surface p-2 font-mono text-xs text-ink outline-none"
          onInput={(e) => setContent(e.currentTarget.value)}
        />
        <div class="flex justify-end">
          <Button variant="primary" onClick={() => void handleSave()}>
            {t.BTN_SAVE}
          </Button>
        </div>
      </Show>
    </div>
  );
};
