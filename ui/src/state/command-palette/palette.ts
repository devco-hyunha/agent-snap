// 커맨드 팔레트 store. 명령을 검색하고 실행한다.
import { createStore } from "solid-js";
import type {
  CommandItem,
  CommandPaletteState,
  CommandPaletteStore,
} from "../../types/command-palette.types";

export const createCommandPaletteStore = (): CommandPaletteStore => {
  const [state, setState] = createStore<CommandPaletteState>({
    isOpen: false,
    query: "",
    commands: [],
    selectedIndex: 0,
  });

  const open = () => {
    setState((s) => {
      s.isOpen = true;
      s.query = "";
      s.selectedIndex = 0;
    });
  };

  const close = () => {
    setState((s) => {
      s.isOpen = false;
    });
  };

  const setQuery = (query: string) => {
    setState((s) => {
      s.query = query;
      s.selectedIndex = 0;
    });
  };

  const selectNext = () => {
    setState((s) => {
      if (s.commands.length === 0) return;
      s.selectedIndex = (s.selectedIndex + 1) % s.commands.length;
    });
  };

  const selectPrev = () => {
    setState((s) => {
      if (s.commands.length === 0) return;
      s.selectedIndex =
        (s.selectedIndex - 1 + s.commands.length) % s.commands.length;
    });
  };

  // 검색어 기준 필터 목록. 실행과 UI 표시가 같은 목록을 쓰도록 정본을 여기 둔다.
  const getFiltered = (): CommandItem[] => {
    const query = state.query.toLowerCase();
    if (!query) return state.commands;
    return state.commands.filter((cmd) => cmd.label.toLowerCase().includes(query));
  };

  const execute = () => {
    const selected = getFiltered()[state.selectedIndex];
    if (selected) {
      selected.action();
      close();
    }
  };

  const registerCommands = (commands: CommandItem[]) => {
    setState((s) => {
      s.commands = commands;
    });
  };

  return {
    get state() {
      return state;
    },
    open,
    close,
    setQuery,
    selectNext,
    selectPrev,
    execute,
    registerCommands,
    getFiltered,
  };
};