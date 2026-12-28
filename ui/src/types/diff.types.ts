// 변경사항 탭 타입. diff 줄, 응답 본문, store 모양만 담는다.

// 서버가 보내는 diff 줄 종류.
export type DiffLineKind = "context" | "deleted" | "added";

// 서버가 보내는 diff 한 줄. 이전·이후 줄 번호를 함께 싣는다.
export interface DiffLineView {
  kind: DiffLineKind;
  old_number: number | null;
  new_number: number | null;
  text: string;
}

// 서버가 보내는 hunk 하나분 묶음.
export interface DiffHunkView {
  header: string;
  lines: DiffLineView[];
}

// 서버가 보내는 파일 하나의 diff.
export interface DiffFileView {
  path: string;
  hunks: DiffHunkView[];
}

// 서버 diff 조회 응답.
export interface DiffResponse {
  files: DiffFileView[];
}

// 변경사항 탭 상태. 파일 목록과 펼침·접힘·상한 여부를 한자리에 모은다.
export interface DiffState {
  files: DiffFileView[];
  collapsed: Record<string, boolean>;
  overflowShown: Record<string, boolean>;
  loading: boolean;
}

// 변경사항 store가 노출하는 면.
export interface DiffStore {
  readonly state: DiffState;
  refresh: () => Promise<void>;
  toggleFile: (path: string) => void;
  showMore: (path: string) => void;
  addComment: (file: string, line: number, text: string) => Promise<void>;
}

// 변경사항 연동 계층 면. 시험에서 가짜 서비스를 주입할 수 있게 함수만 받는다.
export interface DiffService {
  list: () => Promise<DiffResponse>;
  addComment: (file: string, line: number, text: string) => Promise<void>;
}