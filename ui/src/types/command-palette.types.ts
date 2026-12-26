// 커맨드 팔레트 타입.
export interface CommandPaletteState {
  isOpen: boolean;
  query: string;
  commands: CommandItem[];
  selectedIndex: number;
}

export interface CommandItem {
  id: string;
  label: string;
  action: () => void;
}

export interface CommandPaletteStore {
  readonly state: CommandPaletteState;
  open: () => void;
  close: () => void;
  setQuery: (query: string) => void;
  selectNext: () => void;
  selectPrev: () => void;
  execute: () => void;
  registerCommands: (commands: CommandItem[]) => void;
  getFiltered: () => CommandItem[];
}