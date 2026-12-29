// 대화 행 병합·순서 판단·이력 변환 순수 함수. after 번호와 clientId가 권위.
import type { ChatRow } from "../../../types/stream.types";
import type { StoredTurnItem } from "../../../services/types.ts";

/**
 * 행이 들어올 때마다 순서대로 병합하거나 새 행을 추가함.
 * - user_message: 동일 clientId 낙관적 행이 있으면 서버 확정 행으로 치환(중복 방지).
 * - assistant_text: 직전 행이 연속 커서(after - 1)이면 한 행으로 이어 붙임.
 */
export const mergeRow = (rows: ChatRow[], incoming: ChatRow): ChatRow[] => {
  if (incoming.kind === "user_message" && incoming.meta?.clientId) {
    const matchIdx = rows.findIndex(
      (r) => r.kind === "user_message" && r.meta?.clientId === incoming.meta?.clientId,
    );
    if (matchIdx !== -1) {
      const next = [...rows];
      const existingImages = rows[matchIdx]?.meta?.images;
      next[matchIdx] = existingImages && !incoming.meta?.images
        ? { ...incoming, meta: { ...incoming.meta, images: existingImages } }
        : incoming;
      return next;
    }
  }
  if (incoming.kind === "tool_result" && (incoming.meta?.callId || incoming.meta?.toolName)) {
    for (let i = rows.length - 1; i >= 0; i -= 1) {
      const candidate = rows[i];
      const matchesCall =
        incoming.meta.callId && candidate?.meta?.callId
          ? candidate.meta.callId === incoming.meta.callId
          : candidate?.meta?.toolName === incoming.meta.toolName;
      if (
        candidate &&
        candidate.kind === "tool_call" &&
        candidate.meta?.status === "loading" &&
        matchesCall
      ) {
        const next = [...rows];
        next[i] = {
          ...incoming,
          meta: {
            ...candidate.meta,
            ...incoming.meta,
            target: incoming.meta.target || candidate.meta.target,
          },
        };
        return next;
      }
    }
  }
  if (incoming.kind === "assistant_text" || incoming.kind === "reasoning_text") {
    const last = rows[rows.length - 1];
    if (
      last &&
      last.kind === incoming.kind &&
      !last.meta?.fromHistory &&
      last.after === incoming.after - 1
    ) {
      const merged: ChatRow = {
        after: incoming.after,
        kind: incoming.kind,
        text: last.text + incoming.text,
      };
      return [...rows.slice(0, -1), merged];
    }
  }
  return [...rows, incoming];
};

/** 저장된 세션 턴 목록을 대화 행(user_message → assistant_text)으로 변환함. */
export const historyToRows = (turns: readonly StoredTurnItem[]): ChatRow[] => {
  const rows: ChatRow[] = [];
  for (let i = 0; i < turns.length; i += 1) {
    const turn = turns[i];
    const turnIndex = turn.index ?? i + 1;
    if (turn.input.length > 0) {
      rows.push({
        after: 0,
        kind: "user_message",
        text: turn.input,
        meta: { fromHistory: true, turnIndex, timestamp: turn.started_at },
      });
    }
    if (turn.output.length > 0) {
      rows.push({
        after: 0,
        kind: "assistant_text",
        text: turn.output,
        meta: { fromHistory: true, turnIndex, timestamp: turn.ended_at ?? turn.started_at },
      });
    }
  }
  return rows;
};

/** 저장 이력 행과 라이브 보드 행을 중복 없이 합친다(같은 턴 본문 중복 차단). */
export const mergeHistoryAndLive = (
  historyRows: readonly ChatRow[],
  liveRows: readonly ChatRow[],
): ChatRow[] => {
  if (historyRows.length === 0) return [...liveRows];
  if (liveRows.length === 0) return [...historyRows];
  const liveUsers = new Set(
    liveRows.filter((r) => r.kind === "user_message").map((r) => r.text.trim()),
  );
  const liveAssistants = new Set(
    liveRows.filter((r) => r.kind === "assistant_text").map((r) => r.text.trim()),
  );
  const filteredHistory = historyRows.filter((row) => {
    const trimmed = row.text.trim();
    if (row.kind === "user_message" && liveUsers.has(trimmed)) return false;
    if (row.kind === "assistant_text" && liveAssistants.has(trimmed)) return false;
    return true;
  });
  return [...filteredHistory, ...liveRows];
};

/** 마지막 처리 이후의 행만 남김. */
export const filterAfter = (rows: ChatRow[], lastAfter: number): ChatRow[] =>
  rows.filter((r) => r.after > lastAfter);
