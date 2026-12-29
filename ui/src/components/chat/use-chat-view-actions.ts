// 대화 뷰 행 액션 훅. 승인 회신·복사·편집 재전송·재생성·압축을 맡음.
import { getLocale } from "../../constants/locale";
import { compactSession } from "../../services/compact.ts";
import { toChatRowView } from "../../state/chat/chat-row-view.ts";
import type { ChatRowView } from "../../state/chat/types.ts";
import { forkSession } from "../../state/session/session-actions.ts";
import { refreshSessions } from "../../state/session/session-store.ts";
import { useToast } from "../../state/toast/toast.ts";
import type { ApprovalDecision, PromptStore } from "../../types/prompt.types";
import type { ChatViewProps } from "../../types/chat-view.types";
import type { ChatRow } from "../../types/stream.types";

export const useChatViewActions = (
  getStore: () => ChatViewProps["store"],
  getPromptStore: () => PromptStore,
  getSessionId?: () => string,
  onSelectSession?: (id: string) => void,
) => {
  const t = getLocale();
  const toast = useToast();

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

  const editResend = (text: string) => {
    getPromptStore().setText(text);
  };

  const regenerate = (rowIndex: number) => {
    const rows = getStore().state.rows;
    for (let i = rowIndex - 1; i >= 0; i -= 1) {
      if (rows[i].kind === "user_message" && rows[i].text.trim().length > 0) {
        getPromptStore().setText(rows[i].text);
        void getPromptStore().submit();
        return;
      }
    }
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

  return { viewOf, copyText, editResend, regenerate, compact, forkFromTurn };
};
