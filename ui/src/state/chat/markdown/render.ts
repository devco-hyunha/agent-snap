// 마크다운 블록 분리·새니타이즈 순수 모듈. marked + DOMPurify + highlight.js 코어 조합.
import { marked } from "marked";
import DOMPurify from "dompurify";
import { highlightCode } from "./highlight.ts";
import type { MarkdownBlock } from "./types.ts";

const FENCE_RE = /^```([a-zA-Z0-9_+-]*)\s*$/;

/** 스트리밍 중 닫히지 않은 코드 펜스가 있으면 렌더 직전에 임시로 닫는다. */
export const closeUnclosedFence = (source: string): string => {
  const lines = source.split("\n");
  let inside = false;
  for (const line of lines) {
    if (line.trimStart().startsWith("```")) inside = !inside;
  }
  return inside ? `${source}\n\`\`\`` : source;
};

/** HTML 문자열에서 위험한 태그·이벤트 핸들러·javascript: 스킴을 제거한다. */
export const sanitizeMarkdownHtml = (rawHtml: string): string => {
  if (typeof window !== "undefined" && typeof DOMPurify.sanitize === "function") {
    return DOMPurify.sanitize(rawHtml, {
      ALLOWED_URI_REGEXP: /^(?:https?:|mailto:|#)/i,
    });
  }
  // Node 단위 시험 환경 폴백: script/iframe/on* 핸들러·javascript: 링크 제거.
  return rawHtml
    .replace(/<script[\s\S]*?<\/script>/gi, "")
    .replace(/<iframe[\s\S]*?<\/iframe>/gi, "")
    .replace(/\son[a-z]+\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>]+)/gi, "")
    .replace(/href\s*=\s*(["'])\s*javascript:[^"']*\1/gi, 'href="#"');
};

/** 마크다운 본문을 안전한 HTML 조각과 구조화된 코드블록으로 분리한다. */
export const splitMarkdownBlocks = (source: string): MarkdownBlock[] => {
  const closed = closeUnclosedFence(source);
  const lines = closed.split("\n");
  const blocks: MarkdownBlock[] = [];
  let textBuf: string[] = [];
  let codeBuf: string[] = [];
  let inCode = false;
  let codeLang = "";

  const flushText = () => {
    const joined = textBuf.join("\n").trim();
    textBuf = [];
    if (joined.length === 0) return;
    const rawHtml = marked.parse(joined, { async: false, gfm: true, breaks: true }) as string;
    blocks.push({ kind: "html", html: sanitizeMarkdownHtml(rawHtml) });
  };

  for (const line of lines) {
    const trimmed = line.trimStart();
    if (!inCode) {
      const openMatch = trimmed.match(FENCE_RE);
      if (openMatch) {
        flushText();
        inCode = true;
        codeLang = openMatch[1] ?? "";
        codeBuf = [];
        continue;
      }
      textBuf.push(line);
    } else if (trimmed.startsWith("```")) {
      const code = codeBuf.join("\n");
      blocks.push({
        kind: "code",
        lang: codeLang,
        code,
        highlightedHtml: highlightCode(code, codeLang),
        lineCount: code.length === 0 ? 0 : code.split("\n").length,
      });
      inCode = false;
      codeLang = "";
      codeBuf = [];
    } else {
      codeBuf.push(line);
    }
  }
  flushText();
  return blocks;
};
