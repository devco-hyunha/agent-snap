// 파일 쓰기·CRUD·전역 텍스트 검색(grep) HTTP 서비스.
import { authHeaders, resolveRequestUrl } from "./auth.ts";
import { getJson, postJson } from "./http.ts";
import type { FileSearchResult, FileWriteResult } from "./types.ts";

export const writeFileContent = async (
  path: string,
  content: string,
  expectedMtimeMs?: number,
): Promise<{ readonly ok: true; readonly mtimeMs: number } | { readonly ok: false; readonly conflict: boolean }> => {
  const url = await resolveRequestUrl("/files/write");
  const payload: Record<string, unknown> = { path, content };
  if (expectedMtimeMs !== undefined) payload["expected_mtime_ms"] = expectedMtimeMs;
  const res = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify(payload),
  });
  if (res.status === 409) return { ok: false, conflict: true };
  if (!res.ok) return { ok: false, conflict: false };
  const data = (await res.json()) as FileWriteResult;
  return { ok: true, mtimeMs: data.mtime_ms };
};

export const createFileEntry = async (path: string, isDir: boolean): Promise<void> => {
  await postJson("/files/create", { path, is_dir: isDir });
};

export const renameFileEntry = async (from: string, to: string): Promise<void> => {
  await postJson("/files/rename", { from, to });
};

export const deleteFileEntry = async (path: string): Promise<void> => {
  const url = await resolveRequestUrl(`/files?path=${encodeURIComponent(path)}`);
  const res = await fetch(url, { method: "DELETE", headers: await authHeaders() });
  if (!res.ok) throw new Error(`DELETE /files failed: ${res.status}`);
};

export const searchProjectFiles = async (
  query: string,
  caseSensitive = false,
): Promise<FileSearchResult> => {
  const qs = `q=${encodeURIComponent(query)}&case_sensitive=${caseSensitive ? "true" : "false"}`;
  return getJson<FileSearchResult>(`/files/search?${qs}`);
};
