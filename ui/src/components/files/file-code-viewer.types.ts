// 파일 본문 뷰어 props
export interface FileCodeViewerProps {
  readonly content: string | null;
  readonly selectedPath: string | null;
  readonly truncated: boolean;
}
