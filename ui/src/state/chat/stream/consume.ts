// SSE 응답 본문 소비. 빈 줄 단위 블록으로 읽어 행을 store에 넘긴다.
import { EVENT_APPROVAL_DECISION } from "../../../constants/stream.constants.ts";
import { splitSseText } from "./parse.ts";
import { rawEventToRow } from "./convert.ts";
import type { StreamStoreInternals } from "./index.ts";

/** 응답 본문을 빈 줄 단위 블록으로 읽어 store에 행으로 넘긴다. */
export const consumeStreamBody = async (
  body: ReadableStream<Uint8Array>,
  store: StreamStoreInternals,
) => {
  const reader = body.getReader();
  const decoder = new TextDecoder();
  let buffer = "";
  while (true) {
    const { done, value } = await reader.read();
    if (done) break;
    buffer += decoder.decode(value, { stream: true });
    const lastBreak = buffer.lastIndexOf("\n\n");
    if (lastBreak === -1) continue;
    for (const raw of splitSseText(buffer.slice(0, lastBreak + 2))) {
      // 결정 통보는 새 행이 아니라 같은 열쇠의 승인 행을 갱신한다.
      if (raw.event === EVENT_APPROVAL_DECISION) {
        try {
          const payload = JSON.parse(raw.data) as { key?: string; approved?: boolean };
          if (typeof payload.key === "string") store.resolveApproval(payload.key, payload.approved === true);
        } catch {
          // 고장 난 결정 통보는 행으로 흘려보내지 않고 넘긴다.
        }
        continue;
      }
      const row = rawEventToRow(raw);
      if (row) store.pushRow(row);
    }
    buffer = buffer.slice(lastBreak + 2);
  }
};