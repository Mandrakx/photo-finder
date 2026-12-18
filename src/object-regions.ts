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

export type ObjectDetection = {
  read: (photoId: string) => Promise<ObjectRegions | null>;
  analyze: (photoId: string) => Promise<ObjectRegions | null>;
};

export function createObjectDetection(
  read: ObjectDetection['read'],
  analyze: (photoId: string) => Promise<number>,
): ObjectDetection {
  const pending = new Map<string, Promise<ObjectRegions | null>>();
  return {
    read: (photoId) => pending.get(photoId) ?? read(photoId),
    analyze: (photoId) => {
      const current = pending.get(photoId);
      if (current) return current;
      const result = analyze(photoId).then(() => read(photoId)).finally(() => pending.delete(photoId));
      pending.set(photoId, result);
      return result;
    },
  };
}
