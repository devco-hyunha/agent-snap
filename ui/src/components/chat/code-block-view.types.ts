// 코드 블록 뷰가 받는 props.
import type { MarkdownBlock } from "../../state/chat/markdown/types.ts";

export interface CodeBlockViewProps {
  readonly block: Extract<MarkdownBlock, { kind: "code" }>;
}