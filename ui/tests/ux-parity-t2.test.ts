import { describe, it } from "node:test";
import assert from "node:assert/strict";
import { formatChatAsJson, formatChatAsMarkdown } from "../src/state/chat/export.ts";
import type { ChatRow } from "../src/types/stream.types.ts";

describe("ux-parity T2: chat export serialization", () => {
  const sampleRows: ChatRow[] = [
    { after: 1, kind: "user_message", text: "안녕" },
    { after: 2, kind: "assistant_text", text: "반갑습니다" },
  ];

  it("formats conversation as Markdown with role headings", () => {
    const md = formatChatAsMarkdown("sess-42", sampleRows);
    assert.ok(md.includes("# Session sess-42"));
    assert.ok(md.includes("## User\n\n안녕"));
    assert.ok(md.includes("## Assistant\n\n반갑습니다"));
  });

  it("formats conversation as valid JSON with session_id and messages", () => {
    const raw = formatChatAsJson("sess-42", sampleRows);
    const parsed = JSON.parse(raw) as { session_id: string; messages: { text: string }[] };
    assert.equal(parsed.session_id, "sess-42");
    assert.equal(parsed.messages.length, 2);
    assert.equal(parsed.messages[1]?.text, "반갑습니다");
  });
});
