// 파일 확장자 기반 문법 강조 및 다중 행 span 균형 분할 순수 로직.
import { FILE_EXT_TO_LANG } from "../../constants/files.constants.ts";
import { highlightCode } from "../chat/markdown/highlight.ts";

/** 파일 경로 확장자에서 highlight.js 언어 이름을 추출함. */
export const detectFileLanguage = (path: string | null): string | undefined => {
  if (!path) return undefined;
  const dot = path.lastIndexOf(".");
  if (dot < 0) return undefined;
  return FILE_EXT_TO_LANG[path.slice(dot + 1).toLowerCase()];
};

/** 다중 행에 걸친 `<span ...>` 태그를 줄 끝에서 닫고 다음 줄에서 다시 열어 강조 단절을 막음. */
const splitBalancedSpanLines = (html: string): string[] => {
  const openTags: string[] = [];
  return html.split("\n").map((line) => {
    const prefix = openTags.join("");
    const tagRe = /<span\b[^>]*>|<\/span>/g;
    let match: RegExpExecArray | null = tagRe.exec(line);
    while (match !== null) {
      if (match[0] === "</span>") openTags.pop();
      else openTags.push(match[0]);
      match = tagRe.exec(line);
    }
    const suffix = "</span>".repeat(openTags.length);
    return `${prefix}${line}${suffix}`;
  });
};

/** 파일 내용을 안전하게 문법 강조한 줄 단위 HTML 배열로 반환. */
export const highlightFileLines = (content: string, path: string | null): string[] => {
  const lang = detectFileLanguage(path);
  return splitBalancedSpanLines(highlightCode(content, lang ?? ""));
};
