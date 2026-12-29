// Ctrl+P 빠른 열기 요청 파일 경로 공유 시그널.
import { createSignal } from "solid-js";

const [requestedFile, setRequestedFile] = createSignal<{ path: string; seq: number } | null>(null);
let seq = 0;

export const requestOpenFile = (path: string) => {
  seq += 1;
  setRequestedFile({ path, seq });
};

export const useRequestedFile = () => requestedFile;
