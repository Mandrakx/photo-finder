import type { ReactNode } from 'react';

const icons = {
  brand: <><rect x="2.5" y="4.5" width="19" height="15" rx="3" /><circle cx="11" cy="12" r="3.5" /><path d="M17 8h1.5" /></>,
  search: <><circle cx="10.5" cy="10.5" r="6" /><path d="m15 15 5 5" /></>,
  close: <path d="m6 6 12 12M18 6 6 18" />,
  check: <path d="m5 12 4 4L19 6" />,
  panel: <><rect x="3" y="5" width="18" height="14" rx="2" /><path d="M15 5v14" /></>,
  metadata: <><path d="M6 3h8l4 4v14H6zM14 3v5h4M9 12h6m-6 4h6" /></>,
  detection: <><path d="M8 3H3v5m13-5h5v5M3 16v5h5m13-5v5h-5" /><rect x="8" y="8" width="8" height="8" rx="1" /></>,
  zoomIn: <><circle cx="10.5" cy="10.5" r="6" /><path d="m15 15 5 5M8 10.5h5m-2.5-2.5v5" /></>,
  zoomOut: <><circle cx="10.5" cy="10.5" r="6" /><path d="m15 15 5 5M8 10.5h5" /></>,
  fullscreen: <path d="M9 3H3v6m12-6h6v6M3 15v6h6m12-6v6h-6" />,
  chevronLeft: <path d="m15 6-6 6 6 6" />,
  chevronRight: <path d="m9 6 6 6-6 6" />,
  chevronDown: <path d="m6 9 6 6 6-6" />,
  phototheque: <><rect x="3" y="4" width="18" height="16" rx="2" /><circle cx="8" cy="9" r="1" /><path d="m4 17 5-4 3 2 4-5 5 6" /></>,
  dossiers: <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />,
  favoris: <path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-2.9-5.6 2.9 1.1-6.2L3 9.6l6.2-.9z" />,
  albums: <><rect x="6" y="6" width="15" height="14" rx="2" /><path d="M3 16V4a1 1 0 0 1 1-1h13m-9 14 4-3 3 2 3-4 3 3" /></>,
  doublons: <><rect x="8" y="8" width="12" height="12" rx="2" /><path d="M16 4H6a2 2 0 0 0-2 2v10" /></>,
  chronologie: <><circle cx="12" cy="12" r="9" /><path d="M12 7v5l3 2" /></>,
  personnes: <><circle cx="10" cy="7" r="3" /><path d="M3 20v-2a5 5 0 0 1 5-5h4a5 5 0 0 1 5 5v2m1-16a3 3 0 0 1 0 6m1 4a4 4 0 0 1 2 3.5V20" /></>,
  objets: <path d="m12 3 8 4.5v9L12 21l-8-4.5v-9L12 3Zm-8 4.5 8 4.5 8-4.5M12 12v9" />,
  lieux: <><path d="M19 10c0 5-7 11-7 11s-7-6-7-11a7 7 0 1 1 14 0Z" /><circle cx="12" cy="10" r="2" /></>,
  indexation: <><path d="M4 20h16M6 16v-4m6 4V8m6 8V4" /></>,
  parametres: <><path d="M4 6h6m4 0h6M4 12h10m4 0h2M4 18h2m4 0h10" /><circle cx="12" cy="6" r="2" /><circle cx="16" cy="12" r="2" /><circle cx="8" cy="18" r="2" /></>,
} satisfies Record<string, ReactNode>;

export function Icon({ name, size = 16 }: { name: keyof typeof icons; size?: 16 | 18 }) {
  return (
    <svg aria-hidden="true" focusable="false" width={size} height={size} viewBox="0 0 24 24"
      fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round"
      className="shrink-0">
      {icons[name]}
    </svg>
  );
}
