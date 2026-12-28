// 파일 탭 상태 store. 트리 지연 로딩과 선택 파일 내용을 단일 객체로 관리한다.
import { createStore } from "solid-js";
import type { FilesListEntry, FilesService, FilesState, FilesStore } from "../../types/files.types.ts";
import type { FileNode, FlatFileNode } from "../../types/files.types.ts";

/** 부모 경로와 항목 이름을 슬래시로 이어 상대 경로를 만든다. */
const joinPath = (base: string, name: string): string =>
  base.length > 0 ? `${base}/${name}` : name;

/** 서버 항목을 트리 노드로 바꾼다. 하위는 아직 모르므로 null로 둔다. */
const toNode = (parent: string, entry: FilesListEntry): FileNode => ({
  path: joinPath(parent, entry.name),
  name: entry.name,
  isDir: entry.is_dir,
  children: null,
  expanded: false,
});

export const createFilesStore = (service: FilesService): FilesStore => {
  const [state, setState] = createStore<FilesState>({
    nodes: [],
    selectedPath: null,
    content: null,
    truncated: false,
    loading: false,
  });

  const loadList = async (path: string) => {
    try {
      return await service.list(path);
    } catch {
      return null;
    }
  };

  const refresh = async (): Promise<void> => {
    setState((s) => { s.loading = true; });
    const res = await loadList("");
    if (res) setState((s) => { s.nodes = res.entries.map((e) => toNode("", e)); });
    setState((s) => { s.loading = false; });
  };

  const toggleDir = async (path: string): Promise<void> => {
    const node = findNode(state.nodes, path);
    if (!node) return;
    if (node.expanded) {
      setState((s) => { setExpanded(s.nodes, path, false); });
      return;
    }
    if (node.children === null) {
      const res = await loadList(path);
      if (!res) return;
      setState((s) => {
        setChildren(s.nodes, path, res.entries.map((e) => toNode(path, e)));
        setExpanded(s.nodes, path, true);
      });
      return;
    }
    setState((s) => { setExpanded(s.nodes, path, true); });
  };

  const openFile = async (path: string): Promise<void> => {
    setState((s) => { s.loading = true; });
    const res = await loadList(path);
    if (res) {
      setState((s) => {
        s.selectedPath = path;
        s.content = res.content;
        s.truncated = res.truncated;
      });
    }
    setState((s) => { s.loading = false; });
  };

  return {
    get state() {
      return state;
    },
    refresh,
    toggleDir,
    openFile,
  };
};

/** 경계에 맞는 노드를 찾는다. */
const findNode = (nodes: FileNode[], path: string): FileNode | undefined => {
  for (const node of nodes) {
    if (node.path === path) return node;
    if (node.children) {
      const found = findNode(node.children, path);
      if (found) return found;
    }
  }
  return undefined;
};

/** 경로의 노드를 펼침/접힘 상태로 바꾼다. */
const setExpanded = (nodes: FileNode[], path: string, expanded: boolean): void => {
  const node = findNode(nodes, path);
  if (node) node.expanded = expanded;
};

/** 경로의 노드에 하위 항목을 채운다. */
const setChildren = (nodes: FileNode[], path: string, children: FileNode[]): void => {
  const node = findNode(nodes, path);
  if (node) node.children = children;
};

/** 펼친 노드만 깊이와 함께 평탄화한다. 트리는 이 목록만 그린다. */
export const flattenNodes = (nodes: FileNode[]): FlatFileNode[] => {
  const rows: FlatFileNode[] = [];
  const walk = (list: FileNode[], depth: number): void => {
    for (const node of list) {
      rows.push({ node, depth });
      if (node.isDir && node.expanded && node.children) walk(node.children, depth + 1);
    }
  };
  walk(nodes, 0);
  return rows;
};