// 마크다운 슬라이스 타입 정본.
export type MarkdownBlock =
  | { readonly kind: "html"; readonly html: string }
  | {
      readonly kind: "code";
      readonly lang: string;
      readonly code: string;
      readonly highlightedHtml: string;
      readonly lineCount: number;
    };