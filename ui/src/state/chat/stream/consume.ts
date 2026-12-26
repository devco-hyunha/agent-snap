// SSE 응답 본문 소비. 빈 줄 단위 블록으로 읽어 행을 store에 넘긴다.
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
      const row = rawEventToRow(raw);
      if (row) store.pushRow(row);
    }
    buffer = buffer.slice(lastBreak + 2);
  }
};