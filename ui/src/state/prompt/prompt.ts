// 프롬프트 store(입력·컨텍스트 파일·실행·큐 상태 관리 및 전송 위임)
import { createStore } from "solid-js";
import {
  phaseOf, runStateAfterEvent, withAttachments, withoutAttachmentAt, withText,
} from "./prompt-state.ts";
import { collectAttachments } from "./attachments.ts";
import { runRetryTurn, toPreviewImages } from "./prompt-helpers.ts";
import {
  nextClientId, sendApprovalReply, sendInterrupt, sendPromptTurn,
  sendQueueDelete, sendQueueFlush, sendQueueUpdate,
} from "./prompt-transport.ts";
import type { ChatRow } from "../../types/stream.types";
import type {
  ApprovalDecision, PromptAttachmentItem, PromptContext, PromptState, PromptStore,
} from "../../types/prompt.types";

export const createPromptStore = (context: PromptContext): PromptStore => {
  const [state, setState] = createStore<PromptState>({
    text: "", attachments: [], contextFiles: [], contextItems: [], queuedMessages: [], phase: "empty",
    rejections: [], isRunning: false, queueCount: 0, lastFailed: null, selectedModel: "", planMode: false,
  });

  const flushQueue = async (): Promise<void> => {
    if (context.sessionId() === "" || state.queueCount <= 0) return;
    const prevCount = state.queueCount;
    const prevMessages = [...state.queuedMessages];
    const prevRunning = state.isRunning;
    setState((s) => { s.queueCount = 0; s.queuedMessages = []; s.isRunning = true; });
    try {
      await sendQueueFlush(context, state);
    } catch {
      setState((s) => {
        s.queueCount = prevCount;
        s.queuedMessages = prevMessages;
        s.isRunning = prevRunning;
      });
    }
  };

  const submit = async (): Promise<void> => {
    if (state.phase === "sending" || context.sessionId() === "") return;
    const text = state.text.trim();
    if (text.length === 0) { if (state.queueCount > 0) await flushQueue(); return; }
    const sentText = state.text;
    const sentAttachments = state.attachments;
    const sentContextFiles = [...state.contextFiles];
    const sentContextItems = [...state.contextItems];
    const wasRunning = state.isRunning;
    const clientId = nextClientId();
    setState((s) => {
      s.text = ""; s.attachments = []; s.contextFiles = []; s.contextItems = []; s.phase = "sending";
      s.isRunning = true; s.lastFailed = null;
    });
    if (!wasRunning) context.onOptimisticUser?.(clientId, text, sentAttachments.length, toPreviewImages(sentAttachments));
    try {
      await sendPromptTurn(
        context,
        { ...state, contextFiles: sentContextFiles, contextItems: sentContextItems },
        text,
        sentAttachments,
        wasRunning,
        clientId,
      );
      setState((s) => { s.phase = "empty"; if (wasRunning) s.queuedMessages = [...s.queuedMessages, text]; });
    } catch {
      if (!wasRunning) context.onOptimisticFailed?.(clientId);
      setState((s) => {
        s.text = sentText; s.attachments = sentAttachments; s.contextFiles = sentContextFiles;
        s.contextItems = sentContextItems;
        s.isRunning = wasRunning; s.lastFailed = { text: sentText, attachments: sentAttachments };
        s.phase = phaseOf(sentText, sentAttachments.length);
      });
    }
  };

  const updateQueuedMessageAt = async (index: number, msg: string) => {
    await sendQueueUpdate(context, index, msg);
    setState((s) => { if (index >= 0 && index < s.queuedMessages.length) s.queuedMessages[index] = msg; });
  };

  const cancelQueuedMessageAt = async (index: number) => {
    if (await sendQueueDelete(context, index)) {
      setState((s) => {
        s.queueCount = Math.max(0, s.queueCount - 1);
        s.queuedMessages = s.queuedMessages.filter((_, i) => i !== index);
      });
    }
  };

  return {
    get state() { return state; },
    setText: (text: string) => setState((s) => withText(s, text)),
    addFiles: (files: PromptAttachmentItem[]) => {
      const { accepted, rejected } = collectAttachments(files);
      setState((s) => { s.rejections = rejected; if (accepted.length > 0) return withAttachments(s, accepted); });
    },
    removeAttachment: (index: number) => setState((s) => withoutAttachmentAt(s, index)),
    addContextFile: (path: string) => setState((s) => { if (!s.contextFiles.includes(path)) s.contextFiles = [...s.contextFiles, path]; }),
    removeContextFile: (path: string) => setState((s) => { s.contextFiles = s.contextFiles.filter((p) => p !== path); }),
    addContextItem: (chip) => setState((s) => { if (!s.contextItems.some((c) => c.id === chip.id)) s.contextItems = [...s.contextItems, chip]; }),
    removeContextItem: (id: string) => setState((s) => { s.contextItems = s.contextItems.filter((c) => c.id !== id); }),
    submit, flushQueue,
    retryFailedTurn: () => runRetryTurn(context, state, setState),
    interrupt: () => sendInterrupt(context),
    updateQueuedMessage: (msg: string) => updateQueuedMessageAt(state.queueCount - 1, msg),
    updateQueuedMessageAt,
    cancelQueuedMessage: () => cancelQueuedMessageAt(state.queueCount - 1),
    cancelQueuedMessageAt,
    replyApproval: (k: string, d: ApprovalDecision, n?: string) => sendApprovalReply(context, k, d, n),
    updateQueueCount: (count: number) => setState((s) => { s.queueCount = count; }),
    clearQueuedText: () => setState((s) => { s.text = ""; s.phase = "empty"; }),
    applyStreamEvent: (ev: ChatRow["kind"]) => setState((s) => {
      const next = runStateAfterEvent(s, ev);
      if (ev === "session_end") next.queuedMessages = [];
      return next;
    }),
    resetRunState: () => setState((s) => { s.isRunning = false; s.queueCount = 0; s.queuedMessages = []; }),
    setModel: (model: string) => setState((s) => { s.selectedModel = model; }),
    togglePlanMode: () => setState((s) => { s.planMode = !s.planMode; }),
  };
};
