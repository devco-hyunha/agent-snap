// 변경사항 탭 상태 store. diff 목록 로드와 아코디언 펼침, 상한 접힘을 한 곳에서 관리한다.
import { createStore } from "solid-js";
import type { DiffService, DiffState, DiffStore } from "../../types/diff.types.ts";
import { DIFF_MAX_LINES_PER_FILE } from "../../constants/diff.constants.ts";

export const createDiffStore = (service: DiffService): DiffStore => {
  const [state, setState] = createStore<DiffState>({
    files: [],
    collapsed: {},
    overflowShown: {},
    loading: false,
  });

  const refresh = async (): Promise<void> => {
    setState((s) => { s.loading = true; });
    try {
      const res = await service.list();
      setState((s) => { s.files = res.files; });
    } finally {
      setState((s) => { s.loading = false; });
    }
  };

  const toggleFile = (path: string): void => {
    setState((s) => { s.collapsed[path] = !s.collapsed[path]; });
  };

  const showMore = (path: string): void => {
    setState((s) => { s.overflowShown[path] = true; });
  };

  const addComment = async (file: string, line: number, text: string): Promise<void> => {
    if (text.trim().length === 0) return;
    await service.addComment(file, line, text);
  };

  return {
    get state() {
      return state;
    },
    refresh,
    toggleFile,
    showMore,
    addComment,
  };
};

/** 파일의 전체 표시 줄 수. 상한을 넘으면 잘린 줄 수를 계산하는 데 쓴다. */
export const countFileLines = (hunks: { lines: unknown[] }[]): number =>
  hunks.reduce((sum, hunk) => sum + hunk.lines.length, 0);

/** 표시 상한을 넘는 줄 수. 0이면 상한 안에 다 들어온 것. */
export const overflowLines = (total: number): number =>
  Math.max(0, total - DIFF_MAX_LINES_PER_FILE);