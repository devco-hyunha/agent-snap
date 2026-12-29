// 프롬프트 큐·재시도·첨부 미리보기 변환 보조 함수
import { phaseOf } from "./prompt-state.ts";
import { nextClientId, sendPromptTurn } from "./prompt-transport.ts";
import type {
  PromptAttachment,
  PromptContext,
  PromptState,
} from "../../types/prompt.types";

export const toPreviewImages = (items: readonly PromptAttachment[]) =>
  items.map((a) => ({ name: a.name, mediaType: `image/${a.media_type}`, data: a.data }));

export const runRetryTurn = async (
  context: PromptContext,
  state: PromptState,
  setState: (fn: (s: PromptState) => void) => void,
): Promise<void> => {
  const failed = state.lastFailed;
  if (failed === null || context.sessionId() === "") return;
  const clientId = nextClientId();
  setState((s) => { s.lastFailed = null; s.phase = "sending"; s.isRunning = true; });
  context.onOptimisticUser?.(clientId, failed.text, failed.attachments.length, toPreviewImages(failed.attachments));
  try {
    await sendPromptTurn(context, state, failed.text, failed.attachments, false, clientId);
    setState((s) => { s.phase = "empty"; });
  } catch {
    context.onOptimisticFailed?.(clientId);
    setState((s) => {
      s.isRunning = false;
      s.lastFailed = failed;
      s.phase = phaseOf(failed.text, failed.attachments.length);
    });
  }
};
