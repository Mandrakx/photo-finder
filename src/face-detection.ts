export type FaceDetections = {
  faces: readonly {
    face_id: string;
    confirmed_person: { person_id: string; display_name: string } | null;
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
  createPerson: (photoId: string, faceId: string, displayName: string) => Promise<string>;
};
