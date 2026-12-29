// 빠른 파일 열기 모달 props
export interface QuickOpenModalProps {
  readonly open: boolean;
  readonly onSelect: (path: string) => void;
  readonly onClose: () => void;
}
