export type ObjectRegions = {
  model_id: string;
  model_version: string;
  regions: readonly {
    x: number;
    y: number;
    width: number;
    height: number;
    score: number;
    class_id: number;
    label_fr: string;
  }[];
};

export type ObjectStatus = {
  analysis: ObjectRegions | null;
  state: 'queued' | 'running' | 'completed' | 'failed' | 'waiting_source' | 'paused' | null;
};

export type ObjectDetection = {
  read: (photoId: string) => Promise<ObjectStatus>;
  analyze: (photoId: string) => Promise<void>;
  subscribe: (refresh: () => void) => Promise<() => void>;
};
