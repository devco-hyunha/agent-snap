// 파일 store 시험. 루트 로드, 폴더 지연 로드, 파일 열기, 평탄화 규칙을 확인한다.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createFilesStore, flattenNodes } from "../src/state/files/files.ts";
import type { FilesListResponse } from "../src/types/files.types.ts";

const response = (entries: FilesListResponse["entries"], content: string | null = null, truncated = false): FilesListResponse => ({
  path: "",
  entries,
  content,
  truncated,
});

test("refresh: 루트 목록을 불러와 노드에 채운다", async () => {
  const calls: string[] = [];
  const store = createFilesStore({
    list: async (path: string) => {
      calls.push(path);
      return response([{ name: "src", is_dir: true }]);
    },
  });

  await store.refresh();

  assert.deepEqual(calls, [""]);
  assert.equal(store.state.nodes.length, 1);
  assert.equal(store.state.nodes[0]?.name, "src");
});

test("toggleDir: 폴더 첫 펼침 때만 하위 목록을 새로 읽는다", async () => {
  const calls: string[] = [];
  const store = createFilesStore({
    list: async (path: string) => {
      calls.push(path);
      if (path === "") return response([{ name: "src", is_dir: true }]);
      return response([{ name: "main.rs", is_dir: false }]);
    },
  });
  await store.refresh();

  await store.toggleDir("src");
  await store.toggleDir("src");

  assert.deepEqual(calls, ["", "src"]);
  assert.equal(store.state.nodes[0]?.children?.length, 1);
});

test("openFile: 파일 내용을 선택 상태와 함께 담는다", async () => {
  const store = createFilesStore({
    list: async () => response([], "hello", true),
  });

  await store.openFile("note.txt");

  assert.equal(store.state.selectedPath, "note.txt");
  assert.equal(store.state.content, "hello");
  assert.equal(store.state.truncated, true);
});

test("flattenNodes: 펼친 폴더의 하위만 깊이와 함께 내려온다", () => {
  const rows = flattenNodes([
    { path: "a", name: "a", isDir: true, expanded: true, children: [{ path: "a/1", name: "1", isDir: false, children: null, expanded: false }] },
    { path: "b", name: "b", isDir: true, expanded: false, children: null, expanded: false },
  ]);

  assert.deepEqual(rows.map((row) => [row.node.path, row.depth]), [
    ["a", 0],
    ["a/1", 1],
    ["b", 0],
  ]);
});