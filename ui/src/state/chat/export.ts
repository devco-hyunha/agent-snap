// 대화 내보내기(Markdown / JSON) 순수 직렬화 및 브라우저 다운로드 유틸.
import type { ChatRow } from "../../types/stream.types.ts";

/** 대화 행 목록을 Markdown 문서 문자열로 변환. */
export const formatChatAsMarkdown = (sessionId: string, rows: readonly ChatRow[]): string => {
  const header = `# Session ${sessionId || "untitled"}\n`;
  const sections = rows.map((row) => {
    const role =
      row.kind === "user_message"
        ? "User"
        : row.kind === "assistant_text"
          ? "Assistant"
          : row.kind;
    return `## ${role}\n\n${row.text}`;
  });
  return `${header}\n${sections.join("\n\n")}\n`;
};

/** 대화 행 목록을 구조화된 JSON 문자열로 변환. */
export const formatChatAsJson = (sessionId: string, rows: readonly ChatRow[]): string =>
  JSON.stringify(
    {
      session_id: sessionId,
      exported_at: new Date().toISOString(),
      messages: rows.map((row) => ({
        after: row.after,
        kind: row.kind,
        text: row.text,
      })),
    },
    null,
    2,
  );

/** 텍스트 문자열을 지정 파일 이름으로 다운로드 트리거. */
export const downloadTextFile = (filename: string, content: string, mime: string): void => {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
};
