// 자동완성 팝업 props 정본.
export interface AutocompleteOption {
  readonly value: string;
  readonly label: string;
  readonly hint?: string;
}

export interface AutocompletePopupProps {
  title: string;
  options: readonly AutocompleteOption[];
  activeIndex: number;
  onSelect: (value: string) => void;
}

export interface AutocompleteHandle {
  handleKey: (event: KeyboardEvent) => { handled: true; nextText?: string } | { handled: false };
}
