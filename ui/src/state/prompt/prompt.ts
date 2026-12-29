// 프롬프트 store. 입력 상태를 들고 주입된 연동 함수로 turn_async·큐·승인 회신을 보낸다.
import { createStore } from "solid-js";
import {
  phaseOf,
  runStateAfterEvent,
  withAttachments,
  withoutAttachmentAt,
  withSending,
  withText,
} from "./prompt-state.ts";
import { collectAttachments } from "./attachments.ts";
import type { ChatRow } from "../../types/stream.types";
import type {
  ApprovalDecision,
  PromptAttachment,
  PromptAttachmentItem,
  PromptContext,
  PromptState,
  PromptStore,
} from "../../types/prompt.types";

let clientSeq = 0;

/** 낙관적 사용자 메시지 대조용 고유 식별자를 만든다. */
const nextClientId = (): string => {
  clientSeq += 1;
  if (typeof crypto !== "undefined" && typeof crypto.randomUUID === "function") {
    return crypto.randomUUID();
  }
  return `client-${Date.now()}-${clientSeq}`;
};

/**
 * 프롬프트 store를 생성한다. 전송 즉시 입력창을 비우고 낙관적 사용자 메시지를 올린 뒤
 * 비동기 수락(`/turn_async`)으로 백그라운드 실행을 시작한다.
 */
export const createPromptStore = (context: PromptContext): PromptStore => {
  const [state, setState] = createStore<PromptState>({
    text: "",
    attachments: [],
    phase: "empty",
    rejections: [],
    isRunning: false,
    queueCount: 0,
    lastFailed: null,
    selectedModel: "",
    planMode: false,
  });

  const setText = (text: string) => setState((s) => withText(s, text));

  const addFiles = (files: PromptAttachmentItem[]): void => {
    const { accepted, rejected } = collectAttachments(files);
    setState((s) => {
      s.rejections = rejected;
      if (accepted.length > 0) return withAttachments(s, accepted);
    });
  };

  const removeAttachment = (index: number) => setState((s) => withoutAttachmentAt(s, index));

  const submit = async (): Promise<void> => {
    if (state.phase === "sending") return;
    if (context.sessionId() === "") return;
    const text = state.text.trim();
    if (text.length === 0) return;
    const sentText = state.text;
    const sentAttachments = state.attachments;
    const wasRunning = state.isRunning;
    const clientId = nextClientId();
    // 전송 즉시 입력창을 비우고 낙관적 사용자 메시지 + 실행 중 표시를 켠다.
    setState((s) => {
      s.text = "";
      s.attachments = [];
      s.phase = "sending";
      s.isRunning = true;
      s.lastFailed = null;
    });
    if (!wasRunning) {
      context.onOptimisticUser?.(clientId, text, sentAttachments.length);
    }
    try {
      await sendTurn(text, sentAttachments, wasRunning, clientId);
      setState((s) => {
        s.phase = "empty";
      });
    } catch {
      // 전송 실패 시 낙관적 행을 실패로 표시하고 원문·첨부를 복원한다.
      if (!wasRunning) {
        context.onOptimisticFailed?.(clientId);
      }
      setState((s) => {
        s.text = sentText;
        s.attachments = sentAttachments;
        s.isRunning = wasRunning;
        s.lastFailed = { text: sentText, attachments: sentAttachments };
        s.phase = phaseOf(sentText, sentAttachments.length);
      });
    }
  };

  const retryFailedTurn = async (): Promise<void> => {
    const failed = state.lastFailed;
    if (failed === null || context.sessionId() === "") return;
    const clientId = nextClientId();
    setState((s) => {
      s.lastFailed = null;
      s.phase = "sending";
      s.isRunning = true;
    });
    context.onOptimisticUser?.(clientId, failed.text, failed.attachments.length);
    try {
      await sendTurn(failed.text, failed.attachments, false, clientId);
      setState((s) => {
        s.phase = "empty";
      });
    } catch {
      context.onOptimisticFailed?.(clientId);
      setState((s) => {
        s.isRunning = false;
        s.lastFailed = failed;
        s.phase = phaseOf(failed.text, failed.attachments.length);
      });
    }
  };

  const sendTurn = async (
    text: string,
    attachments: PromptAttachment[],
    isQueued: boolean,
    clientId: string,
  ): Promise<void> => {
    const sessionId = context.sessionId();
    if (sessionId === "") return;
    const path = `/sessions/${encodeURIComponent(sessionId)}`;
    if (isQueued) {
      // 실행 중 전송은 큐. 큐 계약은 {message}만 받으므로 첨부는 싣지 않는다.
      await context.send(`${path}/message`, { message: text });
      context.nudgeStream?.();
      return;
    }
    const payload: Record<string, unknown> = {
      prompt: text,
      attachments,
      client_id: clientId,
    };
    if (state.selectedModel && state.selectedModel.length > 0) {
      payload["model"] = state.selectedModel;
    }
    if (state.planMode === true) {
      payload["plan_mode"] = true;
    }
    await context.send(`${path}/turn_async`, payload);
    // 기존 스트림 연결을 유지한 채 대기 타이머만 건너뛰어 델타를 즉시 당겨온다.
    context.nudgeStream?.();
  };

  const interrupt = async (): Promise<void> => {
    const sessionId = context.sessionId();
    if (sessionId === "") return;
    const path = `/sessions/${encodeURIComponent(sessionId)}`;
    await context.send(`${path}/interrupt`, {});
  };

  const replyApproval = async (
    key: string,
    decision: ApprovalDecision,
    note?: string,
  ): Promise<void> => {
    const path = `/approval/${encodeURIComponent(key)}/decision`;
    const body = note && note.length > 0 ? { decision, note } : { decision };
    await context.send(path, body);
  };

  const updateQueueCount = (count: number) => {
    setState((s) => {
      s.queueCount = count;
    });
  };

  const updateQueuedMessage = async (message: string): Promise<void> => {
    const sessionId = context.sessionId();
    const index = state.queueCount - 1;
    if (sessionId === "" || index < 0) return;
    const path = `/sessions/${encodeURIComponent(sessionId)}/queue/${index}`;
    await context.sendPut(path, { message });
  };

  const cancelQueuedMessage = async (): Promise<void> => {
    const sessionId = context.sessionId();
    const index = state.queueCount - 1;
    if (sessionId === "" || index < 0) return;
    const path = `/sessions/${encodeURIComponent(sessionId)}/queue/${index}`;
    await context.sendDelete(path);
    setState((s) => {
      s.queueCount = Math.max(0, s.queueCount - 1);
    });
  };

  // 입력 초안만 비우는 로컬 동작. 서버 큐 취소는 cancelQueuedMessage.
  const clearQueuedText = (): void =>
    setState((s) => {
      s.text = "";
      s.phase = "empty";
    });

  const applyStreamEvent = (event: ChatRow["kind"]) => setState((s) => runStateAfterEvent(s, event));

  const resetRunState = () =>
    setState((s) => {
      s.isRunning = false;
      s.queueCount = 0;
    });

  const setModel = (model: string) =>
    setState((s) => {
      s.selectedModel = model;
    });

  const togglePlanMode = () =>
    setState((s) => {
      s.planMode = !s.planMode;
    });

  // 호환용 export 사용 유지(withSending은 외부 단위 시험에서 직접 검증).
  void withSending;

  return {
    get state() {
      return state;
    },
    setText,
    addFiles,
    removeAttachment,
    submit,
    interrupt,
    replyApproval,
    updateQueueCount,
    updateQueuedMessage,
    cancelQueuedMessage,
    clearQueuedText,
    retryFailedTurn,
    applyStreamEvent,
    resetRunState,
    setModel,
    togglePlanMode,
  };
};
