// 파일 코드 편집기(CodeMirror 6) 프롭 타입 정본.

export interface FileCodeViewerProps {
  readonly content: string | null;
  readonly selectedPath: string | null;
  readonly truncated: boolean;
  readonly onSaved?: () => void;
  readonly onAttachSelection?: (refText: string) => void;
}
