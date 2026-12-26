// 멈춤 버튼 props 정본.
export interface InterruptButtonProps {
  readonly onInterrupt: () => void;
  readonly disabled?: boolean;
}