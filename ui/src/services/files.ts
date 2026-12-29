// 파일 조회 연동 서비스(서버 정본 라우트 호출)
import { getJson } from "./http.ts";
import { FILES_API_PATH } from "../constants/files.constants.ts";
import type { FilesListResponse } from "../types/files.types.ts";

// 지정 경로의 파일 목록 또는 파일 내용 조회
export const fetchFiles = async (path: string): Promise<FilesListResponse> =>
  getJson<FilesListResponse>(`${FILES_API_PATH}?path=${encodeURIComponent(path)}`);

// 프로젝트 전체 파일 상대 경로 재귀 조회
export const fetchRecursiveFiles = async (): Promise<string[]> => {
  const res = await getJson<FilesListResponse>(`${FILES_API_PATH}?recursive=true`);
  return (res.entries ?? [])
    .filter((e) => !e.is_dir && typeof e.name === "string" && e.name.length > 0)
    .map((e) => e.name);
};