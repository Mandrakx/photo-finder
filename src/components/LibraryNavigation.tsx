import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { ActionButton } from './ActionButton';
import { PhotoViewer } from './PhotoViewer';
import { availabilityLabels, VirtualPhotoGrid, type PhotoSummary } from './VirtualPhotoGrid';

const sections = [
  { id: 'phototheque', label: 'Photothèque' },
  { id: 'dossiers', label: 'Dossiers' },
  { id: 'favoris', label: 'Favoris' },
  { id: 'personnes', label: 'Personnes' },
  { id: 'objets', label: 'Objets' },
  { id: 'lieux', label: 'Lieux' },
  { id: 'albums', label: 'Albums' },
  { id: 'doublons', label: 'Doublons' },
  { id: 'chronologie', label: 'Chronologie' },
  { id: 'indexation', label: 'Indexation' },
  { id: 'parametres', label: 'Paramètres' },
] as const;

type Section = typeof sections[number]['id'];
type GallerySection = Exclude<Section, 'indexation' | 'parametres'>;

type AvailabilityFilter = PhotoSummary['availability'] | 'all';
type GalleryContext = { availability: AvailabilityFilter; selection: ReadonlySet<string> };

const emptyGallery: GalleryContext = { availability: 'all', selection: new Set() };
const emptyPhotos: readonly PhotoSummary[] = [];

function currentSection() {
  const hash = window.location.hash.slice(1);
  return sections.find(({ id }) => id === hash)?.id ?? sections[0].id;
}

export function LibraryNavigation({
  collections = {},
  settings,
}: {
  collections?: Partial<Record<GallerySection, readonly PhotoSummary[]>>;
  settings: ReactNode;
}) {
  const [section, setSection] = useState(currentSection);
  const [query, setQuery] = useState('');
  const [detailsOpen, setDetailsOpen] = useState(false);
  const [galleries, setGalleries] = useState<Partial<Record<GallerySection, GalleryContext>>>({});
  const [viewer, setViewer] = useState<{ id: string; index: number } | null>(null);
  const [focusRequest, setFocusRequest] = useState<{ index: number } | null>(null);
  const activeSection = useRef(section);
  const scrollPositions = useRef(new Map<Section, number>());
  const viewport = useRef<HTMLElement>(null);
  const heading = useRef<HTMLHeadingElement>(null);

  useEffect(() => {
    function readLocation() {
      if (viewport.current) {
        scrollPositions.current.set(activeSection.current, viewport.current.scrollTop);
      }
      setSection(currentSection());
      setViewer(null);
      setFocusRequest(null);
    }

    window.addEventListener('hashchange', readLocation);
    return () => window.removeEventListener('hashchange', readLocation);
  }, []);

  useLayoutEffect(() => {
    if (activeSection.current === section) return;
    activeSection.current = section;
    const position = scrollPositions.current.get(section) ?? 0;
    const destination = position > 0 ? viewport.current : heading.current;
    destination?.focus({ preventScroll: true });
    if (viewport.current) {
      viewport.current.scrollTop = position;
    }
  }, [section]);

  const title = sections.find(({ id }) => id === section)?.label;
  const gallery = section === 'indexation' || section === 'parametres' ? null : section;
  const context = (gallery && galleries[gallery]) || emptyGallery;
  const search = query.trim().toLocaleLowerCase('fr');
  const photos = (gallery && collections[gallery]) || emptyPhotos;
  const visible = useMemo(() => {
    if (!search && context.availability === 'all') return photos;
    return photos.filter((photo) => (
      (context.availability === 'all' || photo.availability === context.availability) &&
      (!search || photo.title.toLocaleLowerCase('fr').includes(search))
    ));
  }, [context.availability, photos, search]);
  const selected = useMemo(
    () => context.selection.size > 0 ? visible.find(({ id }) => context.selection.has(id)) : undefined,
    [context.selection, visible],
  );
  const showDetails = gallery !== null && detailsOpen;
  const viewedIndex = viewer && visible[viewer.index]?.id === viewer.id
    ? viewer.index : viewer ? visible.findIndex(({ id }) => id === viewer.id) : -1;

  function openViewer(index: number) {
    const photo = visible[index];
    if (photo) setViewer({ id: photo.id, index });
  }

  function updateGallery(change: Partial<GalleryContext>) {
    if (!gallery) return;
    setGalleries((previous) => ({
      ...previous,
      [gallery]: { ...(previous[gallery] ?? emptyGallery), ...change },
    }));
  }

  function selectPhoto(id: string, additive: boolean) {
    if (!gallery) return;
    setGalleries((previous) => {
      const current = previous[gallery] ?? emptyGallery;
      const selection = additive ? new Set(current.selection) : new Set<string>();
      if (selection.has(id)) {
        selection.delete(id);
      } else {
        selection.add(id);
      }
      return { ...previous, [gallery]: { ...current, selection } };
    });
    setDetailsOpen(true);
  }

  return (
    <div className="library-shell">
      <header className="library-toolbar">
        <p className="whitespace-nowrap text-lg font-semibold">Photo Finder</p>
        <label className="library-search">
          <span className="sr-only">Rechercher des photos</span>
          <input
            className="library-field w-full"
            type="search"
            value={query}
            onChange={(event) => {
              setQuery(event.target.value);
              if (viewport.current && gallery) viewport.current.scrollTop = 0;
            }}
            placeholder="Rechercher des photos"
          />
        </label>
      </header>

      <nav className="library-sidebar" aria-label="Rubriques">
        <ul className="library-links">
          {sections.map(({ id, label }) => (
            <li key={id}>
              <a className="library-link" href={`#${id}`} aria-current={id === section ? 'page' : undefined}>
                {label}
              </a>
            </li>
          ))}
        </ul>
      </nav>

      <main className="library-viewport" ref={viewport} tabIndex={-1} aria-labelledby="section-title">
        <div className="library-content" data-details={showDetails}>
          <section className="min-w-0">
            <div className="library-section-header">
              <h1 id="section-title" ref={heading} tabIndex={-1} className="text-2xl font-semibold">
                {title}
              </h1>
              {gallery && (
                <ActionButton aria-expanded={showDetails} aria-controls="photo-details" onClick={() => setDetailsOpen(!detailsOpen)}>
                  Détails
                </ActionButton>
              )}
            </div>
            {gallery && (
              <>
                <label className="mb-5 flex flex-wrap items-center gap-2 text-sm">
                  Disponibilité
                  <select
                    className="library-field"
                    value={context.availability}
                    onChange={(event) => {
                      updateGallery({ availability: event.target.value as AvailabilityFilter });
                      if (viewport.current) viewport.current.scrollTop = 0;
                    }}
                  >
                    <option value="all">Toutes</option>
                    {Object.entries(availabilityLabels).map(([id, label]) => (
                      <option key={id} value={id}>{label}</option>
                    ))}
                  </select>
                </label>
                {visible.length > 0 ? (
                  <VirtualPhotoGrid
                    key={gallery}
                    photos={visible}
                    selectedIds={context.selection}
                    onSelect={selectPhoto}
                    onOpen={openViewer}
                    focusRequest={focusRequest}
                    viewportRef={viewport}
                  />
                ) : (
                  <p className="library-muted">{photos.length === 0 ? 'Aucune photo chargée.' : 'Aucune photo ne correspond à ces critères.'}</p>
                )}
              </>
            )}
            {section === 'indexation' && <p className="library-muted">Aucun travail d’indexation affiché.</p>}
            {section === 'parametres' && settings}
          </section>

          <aside id="photo-details" aria-label="Détails de la photo" hidden={!showDetails} className="library-details">
            <h2 className="mb-3 text-lg font-semibold">Détails</h2>
            {context.selection.size > 1 ? (
              <p>{context.selection.size.toLocaleString('fr')} photos sélectionnées</p>
            ) : selected ? (
              <>
                <p className="break-words font-medium">{selected.title}</p>
                <p className="library-muted">{availabilityLabels[selected.availability]}</p>
                <ActionButton className="mt-3" onClick={() => openViewer(visible.indexOf(selected))}>
                  Ouvrir la visionneuse
                </ActionButton>
              </>
            ) : <p className="library-muted">Sélectionnez une photo pour voir ses détails.</p>}
          </aside>
        </div>
      </main>
      {viewedIndex >= 0 && (
        <PhotoViewer
          photo={visible[viewedIndex]}
          index={viewedIndex}
          count={visible.length}
          onStep={(step) => openViewer(viewedIndex + step)}
          onClose={() => {
            setViewer(null);
            setFocusRequest({ index: viewedIndex });
          }}
        />
      )}
    </div>
  );
}
