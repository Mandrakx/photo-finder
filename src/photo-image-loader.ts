export type LoadPhotoImage = (photoId: string, receive: (url: string | null) => void) => () => void;

// Keep native decoders bounded even if the user scrolls past several windows in succession.
export function createPhotoImageLoader(read: (photoId: string) => Promise<Blob>): LoadPhotoImage {
  const waiting = new Set<() => Promise<void>>();
  let running = 0;

  function drain() {
    for (const start of waiting) {
      if (running >= 3) break;
      waiting.delete(start);
      running++;
      void start().finally(() => {
        running--;
        drain();
      });
    }
  }

  return (photoId, receive) => {
    let active = true;
    let url: string | undefined;
    async function start() {
      try {
        const image = await read(photoId);
        if (active) {
          url = URL.createObjectURL(image);
          receive(url);
        }
      } catch {
        if (active) receive(null);
      }
    }
    waiting.add(start);
    drain();
    return () => {
      active = false;
      waiting.delete(start);
      if (url) URL.revokeObjectURL(url);
    };
  };
}
