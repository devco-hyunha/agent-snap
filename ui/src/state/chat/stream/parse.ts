// SSE 텍스트 블록 파싱. 빈 줄 단위 블록 → 이벤트 이름·id·data 필드.
import type { RawEvent } from "../../../types/stream.types";

/**
 * 빈 줄 단위 텍스트 블록을 원시 이벤트로 파싱한다.
 *
 * @param block - 빈 줄 단위 텍스트 블록
 * @returns 파싱된 원시 이벤트, 없으면 null
 */
export const parseSseBlock = (block: string): RawEvent | null => {
  let event = "";
  let id = "";
  const dataLines: string[] = [];
  for (const line of block.split("\n")) {
    if (line.startsWith("event:")) {
      event = line.slice(6).trim();
    } else if (line.startsWith("id:")) {
      id = line.slice(3).trim();
    } else if (line.startsWith("data:")) {
      dataLines.push(line.slice(5).trim());
    }
  }
  if (!event && !dataLines.length) return null;
  return { event, id, data: dataLines.join("\n") };
};

/**
 * 전체 텍스트를 빈 줄 기준으로 분리하여 원시 이벤트 배열로 변환한다.
 *
 * @param text - 전체 스트림 텍스트
 * @returns 원시 이벤트 배열
 */
export const splitSseText = (text: string): RawEvent[] =>
  text.split("\n\n").map(parseSseBlock).filter((e): e is RawEvent => e !== null);