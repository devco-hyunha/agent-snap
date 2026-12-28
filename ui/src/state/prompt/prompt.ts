// 프롬프트 store. 입력 상태를 들고 주입된 연동 함수로 turn·큐·승인 회신 보낸다.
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

/**
 * 프롬프트 store를 생성한다. 선택 세션·실행 중 여부는 컨텍스트와 스트림 이벤트가 답하고,
 * 전송은 fetch를 직접 쓰지 않고 주입된 send 연동 함수만 부른다.
 *
 * @param context - 세션 조회와 send 연동 함수
 * @returns 입력 상태 getter와 동작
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
    setState((s) => withSending(s));
    try {
      await sendTurn(text, sentAttachments);
      setState((s) => {
        s.text = "";
        s.attachments = [];
        // 전송 성공 직후 실행 플래그를 켜서 첫 이벤트 전 중복 전송이 큐로 가게 한다.
        s.isRunning = true;
        s.lastFailed = null;
        s.phase = "empty";
      });
    } catch {
      // 전송 실패 입력 복원 지점. 실패 턴 원문은 재시도 자리에 남긴다.
      setState((s) => {
        s.text = sentText;
        s.attachments = sentAttachments;
        s.lastFailed = { text: sentText, attachments: sentAttachments };
        s.phase = phaseOf(sentText, sentAttachments.length);
      });
    }
  };

  const retryFailedTurn = async (): Promise<void> => {
    const failed = state.lastFailed;
    if (failed === null || context.sessionId() === "") return;
    setState((s) => {
      s.lastFailed = null;
      s.phase = "sending";
    });
    try {
      await sendTurn(failed.text, failed.attachments);
      setState((s) => {
        s.isRunning = true;
        s.phase = "empty";
      });
    } catch {
      // 재시도도 실패하면 실패 턴을 다시 재시도 자리에 남긴다.
      setState((s) => {
        s.lastFailed = failed;
        s.phase = phaseOf(failed.text, failed.attachments.length);
      });
    }
  };

  const sendTurn = async (text: string, attachments: PromptAttachment[]): Promise<void> => {
    const sessionId = context.sessionId();
    if (sessionId === "") return;
    const path = `/sessions/${encodeURIComponent(sessionId)}`;
    if (state.isRunning) {
      // 실행 중 전송은 큐. 큐 계약은 {message}만 받으므로 첨부는 싣지 않는다.
      await context.send(`${path}/message`, { message: text });
      return;
    }
    await context.send(`${path}/turn`, { prompt: text, attachments });
    // 메시지 전송 후 스트림 재연결을 위해 선택된 세션의 스트림을 다시 열도록 보장
    if (context.reconnectStream) {
      context.reconnectStream();
    }
  };

  const interrupt = async (): Promise<void> => {
    const sessionId = context.sessionId();
    if (sessionId === "") return;
    const path = `/sessions/${encodeURIComponent(sessionId)}`;
    await context.send(`${path}/interrupt`, {});
  };

  const replyApproval = async (key: string, decision: ApprovalDecision): Promise<void> => {
    const path = `/approval/${encodeURIComponent(key)}/decision`;
    await context.send(path, { decision });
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
  };
};
