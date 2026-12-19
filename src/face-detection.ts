export type PersonOption = {
  person_id: string;
  display_name: string;
  portrait: { photo_id: string; x: number; y: number; width: number; height: number } | null;
};

export type FacePersonChoice =
  | { kind: 'existing'; person_id: string }
  | { kind: 'create'; display_name: string }
  | { kind: 'reassign'; previous_person_id: string; person_id: string };

export type FaceBounds = { x: number; y: number; width: number; height: number };

type PriorFaceRegion = { face_id: string; model_id: string; model_version: string; bounds: FaceBounds };

export type FaceDetections = {
  file_id: string;
  revision: number;
  prior_masks: readonly PriorFaceRegion[];
  prior_confirmations: readonly (PriorFaceRegion & { person: Pick<PersonOption, 'person_id' | 'display_name'> })[];
  faces: readonly {
    face_id: string;
    confirmed_person: Pick<PersonOption, 'person_id' | 'display_name'> | null;
    proposed_person?: Pick<PersonOption, 'person_id' | 'display_name'> | null;
    x: number;
    y: number;
    width: number;
    height: number;
    score?: number;
  }[];
};

export type FaceDetection = {
  read: (photoId: string) => Promise<FaceDetections | null>;
  analyze: (photoId: string) => Promise<FaceDetections>;
  personOptions: () => Promise<PersonOption[]>;
  add: (photoId: string, fileId: string, revision: number, bounds: FaceBounds) => Promise<string>;
  hide: (photoId: string, faceId: string, priorFaceId?: string) => Promise<void>;
  assignPerson: (photoId: string, faceId: string, choice: FacePersonChoice) => Promise<string>;
};
