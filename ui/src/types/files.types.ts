// 파일 탭 타입. 트림 노드, 응답 본문, store 모양만 담는다.

// 트리에 그리는 한 노드. 하위 항목은 첫 펼침 때 지연 로드된다.
export interface FileNode {
  path: string;
  name: string;
  isDir: boolean;
  children: FileNode[] | null;
  expanded: boolean;
}

// 서버가 보내는 목록 한 항목.
export interface FilesListEntry {
  name: string;
  is_dir: boolean;
}

// 서버 파일 조회 응답. 폴더면 entries, 파일이면 content가 찬다.
export interface FilesListResponse {
  path: string;
  entries: FilesListEntry[];
  content: string | null;
  truncated: boolean;
}

// 파일 탭 상태. 노드 트리, 선택 파일, 내용, 상한 잘라냄 여부를 한자리에 모은다.
export interface FilesState {
  nodes: FileNode[];
  selectedPath: string | null;
  content: string | null;
  truncated: boolean;
  loading: boolean;
}

// 파일 연동 계층 면. 시험에서 가짜 서비스를 주입할 수 있게 함수만 받는다.
export interface FilesService {
  list: (path: string) => Promise<FilesListResponse>;
}

// 파일 store가 노출하는 면.
export interface FilesStore {
  readonly state: FilesState;
  refresh: () => Promise<void>;
  toggleDir: (path: string) => Promise<void>;
  openFile: (path: string) => Promise<void>;
}

// 트리를 그릴 때 펼친 노드만 평탄화한 행.
export interface FlatFileNode {
  node: FileNode;
  depth: number;
}