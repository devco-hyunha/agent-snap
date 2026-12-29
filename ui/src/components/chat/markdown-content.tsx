// 마크다운 렌더 컴포넌트. 블록 단위로 나눠 마크다운 HTML과 코드 블록 뷰로 그린다.
import { For, createMemo } from "solid-js";
import { CodeBlockView } from "./code-block-view";
import { splitMarkdownBlocks } from "../../state/chat/markdown/render.ts";
import type { MarkdownContentProps } from "./markdown-content.types.ts";

export const MarkdownContent = (props: MarkdownContentProps) => {
  const blocks = createMemo(() => splitMarkdownBlocks(props.text));
  return (
    <div class="snap-markdown flex flex-col gap-2 text-sm text-ink">
      <For each={blocks()}>
        {(block) =>
          block.kind === "code" ? (
            <CodeBlockView block={block} />
          ) : (
            // DOMPurify로 새니타이즈된 안전한 마크다운 HTML 조각만 렌더.
            // eslint-disable-next-line solid/no-innerhtml
            <div class="snap-prose break-words" innerHTML={block.html} />
          )
        }
      </For>
    </div>
  );
};