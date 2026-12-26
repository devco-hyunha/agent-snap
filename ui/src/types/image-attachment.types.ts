// 이미지 첨부 표시 타입.
export interface ImageAttachmentState {
  id: string;
  name: string;
  mediaType: string;
  data: string;
  overLimit: boolean;
}

export interface ImageAttachmentProps {
  image: ImageAttachmentState;
}