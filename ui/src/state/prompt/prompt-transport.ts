// 프롬프트 전송·큐·중단·승인 회신 HTTP 헬퍼.
import type {
  ApprovalDecision,
  PromptAttachment,
  PromptContext,
  PromptState,
} from "../../types/prompt.types";

let clientSeq = 0;

/** 낙관적 사용자 메시지 대조용 고유 식별자를 만듦. */
export const nextClientId = (): string => {
  clientSeq += 1;
  if (typeof crypto !== "undefined" && typeof crypto.randomUUID === "function") {
    return crypto.randomUUID();
  }
  return `client-${Date.now()}-${clientSeq}`;
};

/** 턴 비동기 전송 또는 실행 중 큐 추가 요청을 보냄. */
export const sendPromptTurn = async (
  context: PromptContext,
  state: PromptState,
  text: string,
  attachments: PromptAttachment[],
  isQueued: boolean,
  clientId: string,
): Promise<void> => {
  const sid = context.sessionId();
  if (sid === "") return;
  const path = `/sessions/${encodeURIComponent(sid)}`;
  if (isQueued) {
    await context.send(`${path}/message`, { message: text });
    context.nudgeStream?.();
    return;
  }
  const payload: Record<string, unknown> = { prompt: text, attachments, client_id: clientId };
  if (state.contextFiles.length > 0) payload["context_files"] = [...state.contextFiles];
  if (state.contextItems && state.contextItems.length > 0) {
    payload["context_items"] = state.contextItems.map((chip) => chip.payload);
  }
  if (state.selectedModel && state.selectedModel.length > 0) payload["model"] = state.selectedModel;
  if (state.planMode === true) payload["plan_mode"] = true;
  await context.send(`${path}/turn_async`, payload);
  context.nudgeStream?.();
};

/** 대기 큐 즉시 전달 요청을 보냄. */
export const sendQueueFlush = async (context: PromptContext, state: PromptState): Promise<void> => {
  const sid = context.sessionId();
  if (sid === "") return;
  const payload: Record<string, unknown> = { client_id: nextClientId() };
  if (state.selectedModel && state.selectedModel.length > 0) payload["model"] = state.selectedModel;
  if (state.planMode === true) payload["plan_mode"] = true;
  await context.send(`/sessions/${encodeURIComponent(sid)}/queue/flush`, payload);
  context.nudgeStream?.();
};

export const sendInterrupt = async (context: PromptContext): Promise<void> => {
  const sid = context.sessionId();
  if (sid !== "") await context.send(`/sessions/${encodeURIComponent(sid)}/interrupt`, {});
};

export const sendQueueUpdate = async (
  context: PromptContext,
  index: number,
  message: string,
): Promise<void> => {
  const sid = context.sessionId();
  if (sid !== "" && index >= 0) {
    await context.sendPut(`/sessions/${encodeURIComponent(sid)}/queue/${index}`, { message });
  }
};

export const sendQueueDelete = async (context: PromptContext, index: number): Promise<boolean> => {
  const sid = context.sessionId();
  if (sid === "" || index < 0) return false;
  await context.sendDelete(`/sessions/${encodeURIComponent(sid)}/queue/${index}`);
  return true;
};

export const sendApprovalReply = async (
  context: PromptContext,
  key: string,
  decision: ApprovalDecision,
  note?: string,
): Promise<void> => {
  const path = `/approval/${encodeURIComponent(key)}/decision`;
  await context.send(path, note && note.length > 0 ? { decision, note } : { decision });
};
