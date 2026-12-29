// 모델 목록 조회 서비스. GET /models에서 안전한 모델 요약만 읽는다.
import { getJson } from "./http.ts";
import type { ModelChoice, ModelsResponse } from "./types.ts";

/** 서버에 설정된 모델 목록을 가져온다. 실패 시 빈 목록 반환. */
export const fetchModels = async (): Promise<ModelChoice[]> => {
  try {
    const res = await getJson<ModelsResponse>("/models");
    return Array.isArray(res.models) ? res.models : [];
  } catch {
    return [];
  }
};