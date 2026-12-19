import { useEffect, useLayoutEffect, useState, useSyncExternalStore } from 'react';
import type { CSSProperties, KeyboardEvent, MouseEvent, PointerEvent as ReactPointerEvent } from 'react';

export type SelectableFace = Readonly<{
  face_id: string;
  photo_id: string;
  group_id: string | null;
}>;

type Point = Pick<PointerEvent, 'clientX' | 'clientY'>;
type Bounds = Pick<DOMRect, 'left' | 'top' | 'right' | 'bottom'>;
type Gesture =
  | { kind: 'brush'; pointerId: number; select: boolean }
  | {
    kind: 'marquee'; pointerId: number; start: Point; container: HTMLElement;
    base: ReadonlySet<string>;
  };

const cardSelector = '[data-face-selection-id]';
const controlSelector = 'button, a[href], input, select, textarea, label, [role="button"], [contenteditable], [data-face-selection-ignore]';

function closestCard(target: EventTarget | null) {
  return (target as Element | null)?.closest?.(cardSelector) ?? null;
}

function isOtherControl(target: EventTarget | null, card: Element | null) {
  const control = (target as Element | null)?.closest?.(controlSelector);
  return control != null && control !== card;
}

function rectangle(start: Point, end: Point): Bounds {
  return {
    left: Math.min(start.clientX, end.clientX),
    top: Math.min(start.clientY, end.clientY),
    right: Math.max(start.clientX, end.clientX),
    bottom: Math.max(start.clientY, end.clientY),
  };
}

function intersects(bounds: Bounds, card: DOMRect) {
  return card.width > 0 && card.height > 0
    && card.left < bounds.right && card.right > bounds.left
    && card.top < bounds.bottom && card.bottom > bounds.top;
}

/** Shared selection and event bindings. The list is ordered as rendered, across all sections. */
export function createFaceSelection(faces: readonly SelectableFace[]) {
  let faceById: ReadonlyMap<string, SelectableFace> = new Map(faces.map(face => [face.face_id, face]));
  let selectedIds: ReadonlySet<string> = new Set();
  let anchor: string | undefined;
  let gesture: Gesture | undefined;
  let marquee: Bounds | null = null;
  const listeners = new Set<() => void>();

  function snapshot() {
    const photos = new Set<string>();
    for (const id of selectedIds) photos.add(faceById.get(id)!.photo_id);
    const marqueeStyle: CSSProperties | null = marquee && {
      position: 'fixed',
      pointerEvents: 'none',
      outline: '1px solid var(--theme-accent)',
      backgroundColor: 'color-mix(in srgb, var(--theme-accent) 20%, transparent)',
      left: marquee.left,
      top: marquee.top,
      width: marquee.right - marquee.left,
      height: marquee.bottom - marquee.top,
    };
    return {
      selectedIds,
      faceById,
      summary: { faceCount: selectedIds.size, distinctPhotoCount: photos.size },
      marqueeStyle,
    };
  }

  let current = snapshot();

  function publish() {
    current = snapshot();
    listeners.forEach(listener => listener());
  }

  function setSelected(next: ReadonlySet<string>) {
    if (next.size === selectedIds.size && [...next].every(id => selectedIds.has(id))) return;
    selectedIds = next;
    publish();
  }

  function stopGesture() {
    gesture = undefined;
    if (marquee) {
      marquee = null;
      publish();
    }
  }

  function clear() {
    anchor = undefined;
    gesture = undefined;
    marquee = null;
    selectedIds = new Set();
    publish();
  }

  function setFaces(faces: readonly SelectableFace[]) {
    const previous = [...faceById.values()];
    if (faces.length === previous.length && faces.every((face, index) => {
      const old = previous[index];
      return face.face_id === old.face_id && face.photo_id === old.photo_id && face.group_id === old.group_id;
    })) return;

    faceById = new Map(faces.map(face => [face.face_id, face]));
    selectedIds = new Set([...selectedIds].filter(id => faceById.has(id)));
    if (anchor !== undefined && !faceById.has(anchor)) anchor = undefined;
    gesture = undefined;
    marquee = null;
    publish();
  }

  function setMembership(faceId: string, select: boolean) {
    if (select === selectedIds.has(faceId)) return;
    const next = new Set(selectedIds);
    if (select) next.add(faceId);
    else next.delete(faceId);
    selectedIds = next;
    publish();
  }

  function activate(faceId: string, extend: boolean) {
    if (!faceById.has(faceId)) return;
    if (extend && anchor !== undefined) {
      const order = [...faceById.keys()];
      const first = order.indexOf(anchor);
      const last = order.indexOf(faceId);
      setSelected(new Set([...selectedIds, ...order.slice(Math.min(first, last), Math.max(first, last) + 1)]));
      return;
    }
    anchor = faceId;
    setMembership(faceId, !selectedIds.has(faceId));
  }

  function selectAll(ids: Iterable<string> = faceById.keys()) {
    const next = new Set(selectedIds);
    for (const id of ids) {
      if (faceById.has(id)) next.add(id);
    }
    setSelected(next);
  }

  function invert(ids: Iterable<string> = faceById.keys()) {
    const next = new Set(selectedIds);
    for (const id of new Set(ids)) {
      if (!faceById.has(id)) continue;
      if (next.has(id)) next.delete(id);
      else next.add(id);
    }
    setSelected(next);
  }

  function canStart(event: ReactPointerEvent<HTMLElement>) {
    return !event.defaultPrevented && !gesture && event.button === 0 && event.pointerType === 'mouse';
  }

  function getCardProps(faceId: string) {
    return {
      'data-face-selection-id': faceId,
      onPointerDown(event: ReactPointerEvent<HTMLElement>) {
        if (!canStart(event) || !faceById.has(faceId) || isOtherControl(event.target, event.currentTarget)) return;
        if (!event.shiftKey) {
          gesture = { kind: 'brush', pointerId: event.pointerId, select: !selectedIds.has(faceId) };
        }
        activate(faceId, event.shiftKey);
      },
      onPointerEnter(event: ReactPointerEvent<HTMLElement>) {
        if (gesture?.kind !== 'brush' || gesture.pointerId !== event.pointerId) return;
        if (!(event.buttons & 1)) stopGesture();
        else if (faceById.has(faceId)) setMembership(faceId, gesture.select);
      },
      onKeyDown(event: KeyboardEvent<HTMLElement>) {
        if (event.defaultPrevented || event.key !== 'Enter' || isOtherControl(event.target, event.currentTarget)) return;
        event.preventDefault();
        if (!event.repeat) activate(faceId, event.shiftKey);
      },
      onClick(event: MouseEvent<HTMLElement>) {
        // Native or assistive activation without a pointerdown.
        if (!event.defaultPrevented && event.detail === 0 && !isOtherControl(event.target, event.currentTarget)) {
          activate(faceId, event.shiftKey);
        }
      },
    };
  }

  const gridProps = {
    onPointerDown(event: ReactPointerEvent<HTMLElement>) {
      if (!canStart(event) || closestCard(event.target) || isOtherControl(event.target, null)) return;
      gesture = {
        kind: 'marquee',
        pointerId: event.pointerId,
        start: { clientX: event.clientX, clientY: event.clientY },
        container: event.currentTarget,
        base: event.ctrlKey || event.metaKey ? selectedIds : new Set(),
      };
    },
    onKeyDown(event: KeyboardEvent<HTMLElement>) {
      if (event.defaultPrevented) return;
      if (event.key === 'Escape') {
        event.preventDefault();
        clear();
      } else if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'a'
          && !isOtherControl(event.target, closestCard(event.target))) {
        event.preventDefault();
        selectAll();
      }
    },
  };

  function move(event: PointerEvent) {
    if (gesture?.pointerId !== event.pointerId) return;
    if (!(event.buttons & 1)) {
      stopGesture();
      return;
    }
    if (gesture.kind !== 'marquee') return;
    const bounds = rectangle(gesture.start, event);
    marquee = bounds;
    const next = new Set(gesture.base);
    gesture.container.querySelectorAll<HTMLElement>(cardSelector).forEach(card => {
      const id = card.dataset.faceSelectionId;
      if (id !== undefined && faceById.has(id) && intersects(bounds, card.getBoundingClientRect())) next.add(id);
    });
    selectedIds = next;
    publish();
  }

  function connect(target: Window) {
    function finish(event: PointerEvent) {
      if (gesture?.pointerId === event.pointerId) stopGesture();
    }
    target.addEventListener('pointermove', move);
    target.addEventListener('pointerup', finish, true);
    target.addEventListener('pointercancel', finish, true);
    target.addEventListener('blur', stopGesture);
    return () => {
      target.removeEventListener('pointermove', move);
      target.removeEventListener('pointerup', finish, true);
      target.removeEventListener('pointercancel', finish, true);
      target.removeEventListener('blur', stopGesture);
      stopGesture();
    };
  }

  return {
    getSnapshot: () => current,
    subscribe(listener: () => void) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    setFaces, getCardProps, gridProps, selectAll, invert, clear, connect,
  };
}

/**
 * Spread gridProps on the common container and getCardProps(id) on each focusable card.
 * Render an aria-hidden overlay with marqueeStyle above the cards, in viewport coordinates.
 * Disable text selection and native image dragging on cards. Mark custom controls with
 * data-face-selection-ignore. For an optional Space preview, prevent the native click on keydown.
 */
export function useFaceSelection(faces: readonly SelectableFace[]) {
  const [selection] = useState(() => createFaceSelection(faces));
  const state = useSyncExternalStore(selection.subscribe, selection.getSnapshot, selection.getSnapshot);
  useLayoutEffect(() => selection.setFaces(faces), [selection, faces]);
  useEffect(() => selection.connect(window), [selection]);
  return {
    ...state,
    getCardProps: selection.getCardProps,
    gridProps: selection.gridProps,
    selectAll: selection.selectAll,
    invert: selection.invert,
    clear: selection.clear,
  };
}
