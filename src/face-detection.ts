export type FaceDetections = {
  faces: readonly {
    face_id: string;
    x: number;
    y: number;
    width: number;
    height: number;
    score: number;
  }[];
};

export type FaceDetection = {
  read: (photoId: string) => Promise<FaceDetections | null>;
  analyze: (photoId: string) => Promise<FaceDetections>;
};
