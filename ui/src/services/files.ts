// 파일 조회 연동 함수. 서버 정본 라우트만 부르며 뷰는 네트워크를 모른다.
import { getJson } from "./http.ts";
import { FILES_API_PATH } from "../constants/files.constants.ts";
import type { FilesListResponse } from "../types/files.types.ts";

/**
 * 지정한 경로의 파일 목록이나 파일 내용을 서버에서 읽는다.
 *
 * @param path - 프로젝트 폴더 아래 상대 경로. 빈 값이면 프로젝트 루트
 * @returns 목록 또는 파일 내용 응답
 */
export const fetchFiles = async (path: string): Promise<FilesListResponse> =>
  getJson<FilesListResponse>(`${FILES_API_PATH}?path=${encodeURIComponent(path)}`);