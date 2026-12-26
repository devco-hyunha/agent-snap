// 대화 행 병합·순서 판단 순수 함수. after 번호가 권위.
import type { ChatRow } from "../../../types/stream.types";

/**
 * 행이 들어올 때마다 순서대로 병합하거나 새 행을 추가한다.
 *
 * @param rows - 현재 행 배열
 * @param incoming - 들어올 행
 * @returns 병합된 행 배열
 */
export const mergeRow = (rows: ChatRow[], incoming: ChatRow): ChatRow[] => {
  if (incoming.kind === "assistant_text") {
    const last = rows[rows.length - 1];
    if (last && last.kind === "assistant_text" && last.after === incoming.after - 1) {
      const merged: ChatRow = {
        after: incoming.after,
        kind: "assistant_text",
        text: last.text + incoming.text,
      };
      return [...rows.slice(0, -1), merged];
    }
  }
  return [...rows, incoming];
};

/**
 * 마지막 처리 이후의 행만 남긴다.
 *
 * @param rows - 전체 행 배열
 * @param lastAfter - 마지막으로 처리한 after 값
 * @returns 필터링된 행 배열
 */
export const filterAfter = (rows: ChatRow[], lastAfter: number): ChatRow[] =>
    rows.filter((r) => r.after > lastAfter);