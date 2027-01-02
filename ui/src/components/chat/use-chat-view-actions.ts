// 대화 뷰 행 액션 훅. 승인 회신·복사·실제 턴 되감기 편집/재생성·내보내기·압축·분기.
import { createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { restoreCheckpoint } from "../../services/checkpoint.ts";
import { compactSession } from "../../services/compact.ts";
import { toChatRowView } from "../../state/chat/chat-row-view.ts";
import {
  downloadTextFile,
  formatChatAsJson,
  formatChatAsMarkdown,
} from "../../state/chat/export.ts";
import type { ChatRowView } from "../../state/chat/types.ts";
import { forkSession } from "../../state/session/session-actions.ts";
import { refreshSessions } from "../../state/session/session-store.ts";
import { useToast } from "../../state/toast/toast.ts";
import type { ApprovalDecision, PromptStore } from "../../types/prompt.types";
import type { ChatViewProps } from "../../types/chat-view.types";
import type { ChatRow } from "../../types/stream.types";
import type { PendingRewind } from "./rewind-confirm-modal.types.ts";

export const useChatViewActions = (
  getStore: () => ChatViewProps["store"],
  getPromptStore: () => PromptStore,
  getSessionId?: () => string,
  onSelectSession?: (id: string) => void,
  onHistoryRefresh?: () => void,
) => {
  const t = getLocale();
  const toast = useToast();
  const [pendingRewind, setPendingRewind] = createSignal<PendingRewind | null>(null);

  const countUserTurnAt = (rowIndex: number): number => {
    const rows = getStore().state.rows;
    let count = 0;
    for (let i = 0; i <= rowIndex && i < rows.length; i += 1) {
      if (rows[i].kind === "user_message") count += 1;
    }
    return Math.max(1, count);
  };

  const viewOf = (row: ChatRow): ChatRowView => {
    const view = toChatRowView(row, () => {}, () => {});
    if (view.approval) {
      const reply = (decision: ApprovalDecision, note?: string): void => {
        const live = getStore().state.rows.find((item) => item.after === row.after);
        const key = live?.meta?.approvalKey ?? view.approval?.key ?? "";
        if (key.length === 0) return;
        const approved = decision !== "deny";
        void getPromptStore()
          .replyApproval(key, decision, note)
          .then(() => getStore().resolveApproval(key, approved))
          .catch(() => toast.showError(t.APPROVAL_REPLY_FAILED));
      };
      view.approval.onApprove = () => reply("allow");
      view.approval.onApproveSession = () => reply("allow_session");
      view.approval.onApprovePattern = () => reply("allow_pattern");
      view.approval.onReject = (note?: string) => reply("deny", note);
    }
    return view;
  };

  const copyText = (text: string) => {
    void navigator.clipboard
      .writeText(text)
      .then(() => toast.showInfo(t.MSG_COPIED))
      .catch(() => toast.showError(t.CLIPBOARD_COPY_FAILED));
  };

  const openEditRewind = (rowIndex: number, text: string) => {
    setPendingRewind({ turnIndex: countUserTurnAt(rowIndex), prompt: text });
  };

  const openRegenerateRewind = (rowIndex: number) => {
    const rows = getStore().state.rows;
    for (let i = rowIndex - 1; i >= 0; i -= 1) {
      if (rows[i].kind === "user_message" && rows[i].text.trim().length > 0) {
        setPendingRewind({ turnIndex: countUserTurnAt(i), prompt: rows[i].text });
        return;
      }
    }
  };

  const confirmRewind = async (prompt: string, restoreCode: boolean) => {
    const target = pendingRewind();
    setPendingRewind(null);
    if (!target) return;
    const sid = getSessionId?.() ?? "";
    if (sid.length > 0) {
      try {
        await restoreCheckpoint(sid, restoreCode ? "both" : "conversation", target.turnIndex);
        onHistoryRefresh?.();
      } catch {
        toast.showError(t.CHECKPOINT_FAILED);
        return;
      }
    }
    getPromptStore().setText(prompt);
    void getPromptStore().submit();
  };

  const exportChat = (format: "md" | "json") => {
    const sid = getSessionId?.() || "session";
    const rows = getStore().state.rows;
    if (format === "md") {
      downloadTextFile(`${sid}.md`, formatChatAsMarkdown(sid, rows), "text/markdown;charset=utf-8");
    } else {
      downloadTextFile(`${sid}.json`, formatChatAsJson(sid, rows), "application/json;charset=utf-8");
    }
    toast.showInfo(t.EXPORT_DONE);
  };

  const compact = () => {
    const sid = getSessionId?.() ?? "";
    if (sid.length === 0) return;
    void compactSession(sid)
      .then((res) => toast.showInfo(res.notices[0] || t.SLASH_COMPACT_DONE))
      .catch(() => toast.showError(t.SLASH_COMPACT_FAILED));
  };

  const forkFromTurn = (turnIndex: number) => {
    const sid = getSessionId?.() ?? "";
    if (sid.length === 0) return;
    void forkSession(sid, turnIndex)
      .then(async (nextId) => {
        toast.showInfo(t.SESSION_FORKED);
        await refreshSessions();
        onSelectSession?.(nextId);
      })
      .catch(() => toast.showError(t.SLASH_COMPACT_FAILED));
  };

  return {
    viewOf,
    copyText,
    openEditRewind,
    openRegenerateRewind,
    pendingRewind,
    cancelRewind: () => setPendingRewind(null),
    confirmRewind,
    exportChat,
    compact,
    forkFromTurn,
  };
};
