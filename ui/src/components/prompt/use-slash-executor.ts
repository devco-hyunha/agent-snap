// 슬래시 명령 실실행 훅(/compact·/plan·/build·/models·/new·/undo·/diff·/export·/clear·/help·커스텀)
import { getLocale } from "../../constants/locale";
import { restoreCheckpoint } from "../../services/checkpoint.ts";
import { compactSession } from "../../services/compact.ts";
import { fetchModels } from "../../services/models.ts";
import type { CustomCommandItem } from "../../state/prompt/autocomplete.types.ts";
import { useToast } from "../../state/toast/toast.ts";
import type { PromptStore } from "../../types/prompt.types";
import type { SlashExecutorCallbacks } from "./use-slash-executor.types.ts";

export const useSlashExecutor = (
  store: PromptStore,
  getSessionId: () => string,
  callbacks?: SlashExecutorCallbacks,
) => {
  const t = getLocale();
  const toast = useToast();

  const execute = (raw: string, customCommands?: readonly CustomCommandItem[]): boolean => {
    const trimmed = raw.trim();
    const parts = trimmed.split(/\s+/);
    const cmd = parts[0]?.toLowerCase() ?? "";
    const rest = trimmed.slice(cmd.length).trim();
    if (!cmd.startsWith("/")) return false;
    if (cmd === "/plan") {
      if (!store.state.planMode) store.togglePlanMode();
      store.setText("");
      return true;
    }
    if (cmd === "/build") {
      if (store.state.planMode) store.togglePlanMode();
      store.setText("");
      return true;
    }
    if (cmd === "/new") {
      store.setText("");
      callbacks?.onNewSession?.();
      return true;
    }
    if (cmd === "/diff") {
      store.setText("");
      callbacks?.onOpenDiff?.();
      return true;
    }
    if (cmd === "/export") {
      store.setText("");
      callbacks?.onExportChat?.();
      return true;
    }
    if (cmd === "/undo") {
      store.setText("");
      const sid = getSessionId();
      if (sid.length === 0) return true;
      void restoreCheckpoint(sid, "conversation")
        .then((res) => {
          if (res.restored_prompt) store.setText(res.restored_prompt);
          callbacks?.onHistoryRefresh?.();
          toast.showInfo(t.CHECKPOINT_RESTORED);
        })
        .catch(() => toast.showError(t.CHECKPOINT_FAILED));
      return true;
    }
    if (cmd === "/clear") {
      store.setText("");
      callbacks?.onClearChat?.();
      toast.showInfo(t.SLASH_CLEARED);
      return true;
    }
    if (cmd === "/help") {
      store.setText("");
      toast.showInfo(t.SLASH_HELP_TEXT);
      return true;
    }
    if (cmd === "/models") {
      store.setText("");
      void fetchModels()
        .then((list) => {
          const names = list.map((m) => m.name).join(", ") || "-";
          toast.showInfo(`${t.SLASH_MODELS_HEADER}: ${names}`);
        })
        .catch(() => {});
      return true;
    }
    if (cmd === "/compact") {
      store.setText("");
      const sid = getSessionId();
      if (sid.length === 0) return true;
      void compactSession(sid)
        .then((res) => toast.showInfo(res.notices[0] || t.SLASH_COMPACT_DONE))
        .catch(() => toast.showError(t.SLASH_COMPACT_FAILED));
      return true;
    }
    const matched = customCommands?.find((item) => item.command.toLowerCase() === cmd);
    if (matched) {
      const expanded = rest.length > 0 ? `${matched.content}\n\n${rest}` : matched.content;
      store.setText(expanded);
      return true;
    }
    return false;
  };

  return { execute };
};
