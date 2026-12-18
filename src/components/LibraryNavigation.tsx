import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { createLibrarySearch, type SearchState, type SearchTransport } from '../library-search';
import type { DetailLookup, PhotoDetails, UpdatePersonalTag, UpdatePersonalText } from '../photo-details';
import type { LoadPhotoImage } from '../photo-image-loader';
import { usePhotoDetails } from '../use-photo-details';
import { FolderTree } from './FolderTree';
import { ActionButton } from './ActionButton';
import { PersonalTags } from './PersonalTags';
import { PersonalText } from './PersonalText';
import { PhotoViewer } from './PhotoViewer';
import type { FaceDetection } from '../face-detection';
import type { ObjectDetection } from '../object-regions';
import { SearchFilters } from './SearchFilters';
import { StatusMessage } from './StatusMessage';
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
  indexing,
  readDetails,
  updatePersonalTag,
  updatePersonalText,
  loadThumbnail,
  loadPreview,
  objectDetection,
  faceDetection,
  importing,
  importRevision,
  importStatus,
  importSucceeded,
  onFoldersIndexed,
  searchPhotos,
  settings,
}: {
  collections?: Partial<Record<GallerySection, readonly PhotoSummary[]>>;
  indexing: ReactNode;
  readDetails: DetailLookup;
  updatePersonalTag: UpdatePersonalTag;
  updatePersonalText: UpdatePersonalText;
  loadThumbnail?: LoadPhotoImage;
  loadPreview?: LoadPhotoImage;
  objectDetection?: ObjectDetection;
  faceDetection?: FaceDetection;
  importing: boolean;
  importRevision: number;
  importStatus: ReactNode;
  importSucceeded: boolean;
  onFoldersIndexed: () => void;
  searchPhotos: SearchTransport;
  settings: ReactNode;
}) {
  const [section, setSection] = useState(currentSection);
  const [query, setQuery] = useState('');
  const [keyword, setKeyword] = useState('');
  const [searchState, setSearchState] = useState<SearchState>({ status: 'idle' });
  const [filterLabels, setFilterLabels] = useState<ReadonlyMap<string, string>>(new Map());
  const search = useMemo(() => createLibrarySearch(searchPhotos, setSearchState), [searchPhotos]);
  useEffect(() => {
    void search.submit('');
    return search.reset;
  }, [search]);

  useEffect(() => {
    if (!importing) return;
    const timer = window.setInterval(() => { void search.refresh(); }, 1500);
    return () => window.clearInterval(timer);
  }, [search, importing]);

  useEffect(() => {
    if (importRevision > 0) void search.refresh(true);
  }, [search, importRevision]);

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
  const gallery = section === 'indexation' || section === 'parametres' || section === 'dossiers' ? null : section;
  const context = (gallery && galleries[gallery]) || emptyGallery;
  const searching = gallery === 'phototheque' && searchState.status !== 'idle';
  const page = searchState.status === 'idle' ? undefined : searchState.page;
  const sectionPhotos = (gallery && collections[gallery]) || emptyPhotos;
  const photos = useMemo(() => {
    if (!searching) return sectionPhotos;
    if (!page) return emptyPhotos;
    const known = new Map(sectionPhotos.map((photo) => [photo.id, photo]));
    return page.items.map(({ photo_id, thumbnail_ref, availability }) => ({
      ...known.get(photo_id),
      id: photo_id,
      thumbnailRef: thumbnail_ref,
      title: known.get(photo_id)?.title ?? 'Photo',
      availability,
    }));
  }, [page, searching, sectionPhotos]);
  const visible = useMemo(() => {
    if (context.availability === 'all') return photos;
    return photos.filter((photo) => photo.availability === context.availability);
  }, [context.availability, photos]);
  const selected = useMemo(
    () => context.selection.size > 0 ? visible.find(({ id }) => context.selection.has(id)) : undefined,
    [context.selection, visible],
  );
  const showDetails = gallery !== null && detailsOpen;
  const viewedIndex = viewer && visible[viewer.index]?.id === viewer.id
    ? viewer.index : viewer ? visible.findIndex(({ id }) => id === viewer.id) : -1;

  const target = viewedIndex >= 0 ? visible[viewedIndex]
    : showDetails && context.selection.size === 1 ? selected : undefined;
  const [sheetUpdate, setSheetUpdate] = useState<{ read: DetailLookup; details?: PhotoDetails }>();
  const detailState = usePhotoDetails(searching ? readDetails : undefined, target?.id, sheetUpdate);
  const details = detailState?.details;
  const viewedPhoto = viewedIndex >= 0 ? visible[viewedIndex] : undefined;

  function submitSearch(text: string, exact: string) {
    if (section !== 'phototheque') window.location.hash = 'phototheque';
    setViewer(null);
    if (viewport.current) viewport.current.scrollTop = 0;
    void search.submit(text, exact);
  }

  function openImportedPhotos() {
    setQuery('');
    setKeyword('');
    setGalleries((previous) => ({
      ...previous,
      phototheque: { ...(previous.phototheque ?? emptyGallery), availability: 'all' },
    }));
    submitSearch('', '');
  }

  function filterByKeyword(word: string) {
    setKeyword(word);
    submitSearch(query, word);
  }

  async function saveAnnotation(request: Promise<PhotoDetails>) {
    try {
      const updated = await request;
      setSheetUpdate({ read: readDetails, details: updated });
      void search.refresh(true);
    } catch (error) {
      setSheetUpdate({ read: readDetails });
      throw error;
    }
  }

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
        <form
          className="library-search flex flex-wrap items-center gap-2"
          role="search"
          onSubmit={(event) => {
            event.preventDefault();
            submitSearch(query, keyword);
          }}
        >
          <label htmlFor="library-search-query" className="sr-only">Rechercher des photos</label>
          <input
            className="library-field min-w-0 flex-1"
            id="library-search-query"
            type="search"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Rechercher des photos"
          />
          <label className="flex items-center gap-2 text-sm">
            Mot-clé exact
            <input className="library-field" value={keyword} onChange={(event) => setKeyword(event.target.value)} />
          </label>
          <ActionButton variant="primary" type="submit">Rechercher</ActionButton>
          {(query || keyword || page?.visual_text || page?.filters.objects.length) ? (
            <ActionButton variant="ghost" onClick={() => {
              setQuery('');
              setKeyword('');
              submitSearch('', '');
            }}>
              Réinitialiser
            </ActionButton>
          ) : null}
        </form>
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
            {importStatus}
            {importSucceeded && (
              <ActionButton className="mb-3" onClick={openImportedPhotos}>
                Ouvrir la photothèque
              </ActionButton>
            )}
            {gallery && (
              <>
                {searching && searchState.status === 'pending' && (
                  <StatusMessage tone="pending">Recherche en cours…</StatusMessage>
                )}
                {searching && searchState.status === 'error' && (
                  <StatusMessage tone="error">La recherche est momentanément indisponible.</StatusMessage>
                )}
                {searching && searchState.status === 'ready' && (
                  <StatusMessage tone="ready">
                    {page?.suggestions.length ? 'Analyse partielle. Des personnes ou des lieux restent à préciser.'
                      : photos.length === 0 && 'query' in searchState.criteria && !searchState.criteria.query
                        ? <>La photothèque est vide. <a className="underline" href="#parametres">Ajouter un dossier</a></>
                      : photos.length === 0 ? 'Aucune photo ne correspond à la recherche.'
                        : `${photos.length.toLocaleString('fr')} ${photos.length === 1 ? 'photo trouvée' : 'photos trouvées'}.`}
                  </StatusMessage>
                )}
                {searching && page && searchState.status !== 'pending' && (
                  <SearchFilters
                    key={JSON.stringify(page.filters)}
                    page={page}
                    labels={filterLabels}
                    onEdit={(filters, suggestion, selected) => {
                      if (selected) setFilterLabels((previous) => new Map(previous).set(selected.id, selected.label));
                      if (viewport.current) viewport.current.scrollTop = 0;
                      setViewer(null);
                      setKeyword(filters.objects[0] ?? '');
                      void search.edit(filters, page, suggestion);
                    }}
                  />
                )}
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
                    lookup={searching ? readDetails : undefined}
                    loadThumbnail={searching ? loadThumbnail : undefined}
                    importRevision={importRevision}
                    key={gallery}
                    photos={visible}
                    selectedIds={context.selection}
                    onSelect={selectPhoto}
                    onOpen={openViewer}
                    focusRequest={focusRequest}
                    viewportRef={viewport}
                  />
                ) : (!searching || photos.length > 0) && (
                  <p className="library-muted">{photos.length === 0 ? 'Aucune photo chargée.' : 'Aucune photo ne correspond à ces critères.'}</p>
                )}
                {searching && page?.next_cursor && (
                  <ActionButton
                    className="mt-4"
                    busy={searchState.status === 'pending'}
                    onClick={() => void search.loadMore(searchState.criteria, page)}
                  >
                    Afficher la suite
                  </ActionButton>
                )}
              </>
            )}
            {section === 'dossiers' && (
              <FolderTree viewportRef={viewport} readDetails={readDetails} loadThumbnail={loadThumbnail}
                loadPreview={loadPreview} importRevision={importRevision} onIndexed={onFoldersIndexed} />
            )}
            {section === 'indexation' && indexing}
            {section === 'parametres' && settings}
          </section>

          <aside id="photo-details" aria-label="Détails de la photo" hidden={!showDetails} className="library-details">
            <h2 className="mb-3 text-lg font-semibold">Détails</h2>
            {context.selection.size > 1 ? (
              <p>{context.selection.size.toLocaleString('fr')} photos sélectionnées</p>
            ) : selected ? (
              <>
                <p className="break-words font-medium">{details?.photo_id === selected.id ? details.name : selected.title}</p>
                <p className="library-muted">{availabilityLabels[selected.availability]}</p>
                {details?.photo_id === selected.id ? (
                  <>
                    <dl className="mt-4 grid gap-2">
                      <dt className="font-semibold">Appareil</dt>
                      <dd>{details.model || 'Non renseigné'}</dd>
                      <dt className="font-semibold">Mots-clés importés</dt>
                      <dd className="flex flex-wrap gap-2">
                        {details.imported_keywords.length ? details.imported_keywords.map((word) => (
                          <ActionButton key={word} aria-label={`Filtrer par le mot-clé exact ${word}`}
                            onClick={() => filterByKeyword(word)}>{word}</ActionButton>
                        )) : 'Aucun'}
                      </dd>
                    </dl>
                    <PersonalTags key={details.photo_id} tags={details.personal_keywords}
                      onChange={(tag, add) => saveAnnotation(updatePersonalTag(details.photo_id, details.annotation_revision, tag, add))}
                      onFilter={filterByKeyword} />
                    <PersonalText key={details.photo_id + '-text'} text={details.personal_text}
                      onSave={(value) => saveAnnotation(updatePersonalText(details.photo_id, details.annotation_revision, value))} />
                  </>
                ) : searching && !viewer && (
                  <p role="status">{detailState ? 'Fiche indisponible.' : 'Chargement de la fiche…'}</p>
                )}
                <ActionButton variant="primary" className="mt-3" onClick={() => openViewer(visible.indexOf(selected))}>
                  Ouvrir la visionneuse
                </ActionButton>
              </>
            ) : <p className="library-muted">Sélectionnez une photo pour voir ses détails.</p>}
          </aside>
        </div>
      </main>
      {viewedPhoto && (
        <PhotoViewer
          loadThumbnail={searching ? loadThumbnail : undefined}
          loadPreview={searching ? loadPreview : undefined}
          objectDetection={searching ? objectDetection : undefined}
          faceDetection={searching ? faceDetection : undefined}
          importRevision={importRevision}
          personalKeywords={details?.photo_id === viewedPhoto.id ? details.personal_keywords : undefined}
          personalText={details?.photo_id === viewedPhoto.id ? details.personal_text : undefined}
          photo={details?.photo_id === viewedPhoto.id ? {
            ...viewedPhoto,
            title: details.name,
            metadata: {
              ...viewedPhoto.metadata,
              camera: details.model ? { extracted: details.model } : undefined,
              keywords: { extracted: details.imported_keywords.join(', ') },
            },
          } : viewedPhoto}
          index={viewedIndex}
          count={visible.length}
          onStep={(step) => openViewer(viewedIndex + step)}
          onClose={() => {
            setViewer(null);
            if (context.selection.size <= 1) updateGallery({ selection: new Set([viewedPhoto.id]) });
            setFocusRequest({ index: viewedIndex });
          }}
        />
      )}
    </div>
  );
}
