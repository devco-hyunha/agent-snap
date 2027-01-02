// 확장자별 CodeMirror 6 언어 패키지 동적 로드(초기 번들 최소화, 미지원 확장자는 일반 텍스트 폴백).
import type { Extension } from "@codemirror/state";

export const loadCodeMirrorLanguage = async (filePath: string | null): Promise<Extension> => {
  if (!filePath) return [];
  const ext = filePath.split(".").pop()?.toLowerCase() ?? "";
  try {
    if (ext === "rs") return (await import("@codemirror/lang-rust")).rust();
    if (ext === "ts" || ext === "tsx") {
      return (await import("@codemirror/lang-javascript")).javascript({
        typescript: true,
        jsx: ext === "tsx",
      });
    }
    if (ext === "js" || ext === "jsx" || ext === "mjs" || ext === "cjs") {
      return (await import("@codemirror/lang-javascript")).javascript({ jsx: ext === "jsx" });
    }
    if (ext === "json" || ext === "jsonc") return (await import("@codemirror/lang-json")).json();
    if (ext === "md" || ext === "markdown") return (await import("@codemirror/lang-markdown")).markdown();
    if (ext === "py") return (await import("@codemirror/lang-python")).python();
    if (ext === "css" || ext === "scss") return (await import("@codemirror/lang-css")).css();
    if (ext === "html" || ext === "htm" || ext === "xml") {
      return (await import("@codemirror/lang-html")).html();
    }
  } catch {
    return [];
  }
  return [];
};
