import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { createLibrarySearch, type SearchState, type SearchTransport } from '../library-search';
import type { DetailLookup, PhotoDetails, UpdatePersonalTag, UpdatePersonalText } from '../photo-details';
import type { LoadPhotoImage } from '../photo-image-loader';
import { usePhotoDetails } from '../use-photo-details';
import { invoke } from '@tauri-apps/api/core';
import { FaceReview } from './FaceReview';
import { FolderTree } from './FolderTree';
import { ActionButton } from './ActionButton';
import { Icon } from './Icons';
import { PersonalTags } from './PersonalTags';
import { PersonalText } from './PersonalText';
import { PhotoViewer } from './PhotoViewer';
import type { FaceDetection } from '../face-detection';
import type { ObjectDetection } from '../object-regions';
import { SearchFilters } from './SearchFilters';
import { StatusMessage } from './StatusMessage';
import { availabilityLabels, VirtualPhotoGrid, type PhotoSummary } from './VirtualPhotoGrid';

const navigation = [
  { label: 'Bibliothèque', sections: [
    { id: 'phototheque', label: 'Photothèque' },
    { id: 'dossiers', label: 'Dossiers' },
    { id: 'favoris', label: 'Favoris' },
    { id: 'albums', label: 'Albums' },
    { id: 'doublons', label: 'Doublons' },
  ] },
  { label: 'Explorer', sections: [
    { id: 'chronologie', label: 'Chronologie' },
    { id: 'personnes', label: 'Personnes' },
    { id: 'objets', label: 'Objets' },
    { id: 'lieux', label: 'Lieux' },
  ] },
  { label: 'Système', sections: [
    { id: 'indexation', label: 'Indexation' },
    { id: 'parametres', label: 'Paramètres' },
  ] },
] as const;

type NavigationItem = typeof navigation[number]['sections'][number];
const sections: readonly NavigationItem[] = navigation.flatMap<NavigationItem>((group) => group.sections);
type Section = NavigationItem['id'];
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

  const title = sections.find(({ id }) => id === section)?.label ?? sections[0].label;
  const gallery = section === 'indexation' || section === 'parametres' || section === 'dossiers' || section === 'personnes' ? null : section;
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
  const criteria = searchState.status === 'ready' ? searchState.criteria : null;
  const unfiltered = criteria && ('query' in criteria ? !criteria.query
    : !criteria.visual_text && !criteria.filters.person_ids.length && !criteria.filters.place_id
      && !criteria.filters.dates && !criteria.filters.objects.length);
  const [rescan, setRescan] = useState({ pending: false, message: '' });

  async function rescanSelection() {
    const photos = Array.from(context.selection);
    setRescan({ pending: true, message: '' });
    let checked = 0;
    for (const photoId of photos) {
      try {
        await invoke('rescan_photo_faces', { photoId });
        checked += 1;
      } catch {
        // Continuer avec les autres photos de la sélection.
      }
    }
    setRescan({
      pending: false,
      message: checked === photos.length
        ? `Rescan terminé pour ${checked} sur ${photos.length}. Cadres et décisions conservés.`
        : `Rescan terminé pour ${checked} sur ${photos.length}. Autres photos sans analyse compatible, inaccessibles ou avec des cadres différents.`,
    });
  }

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

  function closeDetails() {
    setDetailsOpen(false);
    if (selected) setFocusRequest({ index: visible.indexOf(selected) });
    else heading.current?.focus();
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
        <p className="library-brand"><Icon name="brand" size={18} />Photo Finder</p>
        <form
          className="library-search"
          role="search"
          onSubmit={(event) => {
            event.preventDefault();
            submitSearch(query, keyword);
          }}
        >
          <div className="library-search-query">
            <label htmlFor="library-search-query" className="sr-only">Rechercher des photos</label>
            <Icon name="search" size={18} />
            <input
              className="library-field"
              id="library-search-query"
              type="search"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder="Rechercher…"
            />
          </div>
          <label className="library-search-keyword">
            <span>Mot-clé exact</span>
            <input className="library-field" value={keyword} onChange={(event) => setKeyword(event.target.value)} />
          </label>
          <div className="library-search-actions">
            <ActionButton variant="primary" type="submit">Rechercher</ActionButton>
            {(query || keyword || page?.visual_text || page?.filters.objects.length || page?.filters.person_ids.length
              || page?.filters.place_id || page?.filters.dates || page?.suggestions.length) ? (
              <ActionButton variant="ghost" className="inline-flex items-center gap-1.5"
                aria-label="Réinitialiser" title="Réinitialiser" onClick={() => {
                setQuery('');
                setKeyword('');
                submitSearch('', '');
                document.getElementById('library-search-query')?.focus();
              }}>
                <Icon name="close" /> <span className="library-reset-label">Réinitialiser</span>
              </ActionButton>
            ) : null}
          </div>
        </form>
      </header>

      <nav className="library-sidebar" aria-label="Rubriques">
        {navigation.map(({ label, sections: links }) => (
          <div className="library-nav-group" key={label}>
            <p className="library-nav-label">{label}</p>
            <ul className="library-links" aria-label={label}>
              {links.map(({ id, label }) => (
                <li key={id}>
                  <a className="library-link" href={`#${id}`} aria-current={id === section ? 'page' : undefined}>
                    <Icon name={id} size={18} /> {label}
                  </a>
                </li>
              ))}
            </ul>
          </div>
        ))}
      </nav>

      <main className="library-viewport" ref={viewport} tabIndex={-1} aria-labelledby="section-title"
        onKeyDown={(event) => {
          if (event.key === 'Escape' && showDetails && !viewer && !event.defaultPrevented
              && !event.nativeEvent.isComposing && !(event.target instanceof Element && event.target.matches('input, textarea, select'))) {
            closeDetails();
          }
        }}>
        <div className="library-content" data-details={showDetails}>
          <section className="min-w-0">
            <div className="library-section-header">
              <div className="library-section-title">
                <h1 id="section-title" ref={heading} tabIndex={-1} className="text-2xl font-semibold">{title}</h1>
                {gallery && (!searching || page) && (
                  <p className="library-result-count" aria-live="polite">
                    {visible.length.toLocaleString('fr')} {visible.length === 1 ? 'photo' : 'photos'}
                  </p>
                )}
              </div>
              {gallery && (
                <div className="library-gallery-actions">
                  <label className="library-availability">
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
                  {faceDetection && <ActionButton disabled={context.selection.size === 0 || rescan.pending}
                    busy={rescan.pending} onClick={() => void rescanSelection()}>
                    Rescanner la sélection
                  </ActionButton>}
                  <ActionButton className="inline-flex items-center gap-2" aria-expanded={showDetails}
                    aria-controls="photo-details" onClick={() => setDetailsOpen(!detailsOpen)}>
                    <Icon name="panel" /> Détails
                  </ActionButton>
                </div>
              )}
            </div>
            {(importStatus || importSucceeded) && (
              <div className="mb-4 flex flex-wrap items-center gap-3">
                {importStatus}
                {importSucceeded && <ActionButton onClick={openImportedPhotos}>Ouvrir la photothèque</ActionButton>}
              </div>
            )}
            {gallery && rescan.message && <p role="status">{rescan.message}</p>}
            {gallery && (
              <>
                {searching && searchState.status === 'pending' && (
                  <StatusMessage tone="pending">Recherche en cours…</StatusMessage>
                )}
                {searching && searchState.status === 'error' && (
                  <StatusMessage tone="error">La recherche est momentanément indisponible.</StatusMessage>
                )}
                {searching && criteria && !!page?.suggestions.length && (
                  <StatusMessage tone="ready">
                    Analyse partielle. Des personnes ou des lieux restent à préciser.
                  </StatusMessage>
                )}
                {searching && unfiltered && photos.length === 0 && !page?.next_cursor && (
                  <StatusMessage tone="ready">
                    La photothèque est vide. <a className="underline" href="#parametres">Ajouter un dossier</a>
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
                      heading.current?.focus({ preventScroll: true });
                      setViewer(null);
                      setKeyword(filters.objects[0] ?? '');
                      void search.edit(filters, page, suggestion);
                    }}
                  />
                )}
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
                ) : (!searching || (criteria && (!unfiltered || photos.length > 0 || page?.next_cursor))) && (
                  <p className="library-muted" role="status">
                    {!searching && photos.length === 0 ? 'Aucune photo chargée.' : 'Aucune photo chargée ne correspond à ces critères.'}
                  </p>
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
            {section === 'personnes' && faceDetection && (
              <FaceReview faceDetection={faceDetection} loadPreview={loadPreview}
                loadThumbnail={loadThumbnail} importRevision={importRevision} onFindPeople={(people) => {
                  setQuery('');
                  setKeyword('');
                  setFilterLabels(new Map(people.map(person => [person.person_id, person.display_name])));
                  setGalleries(previous => ({
                    ...previous, phototheque: { ...emptyGallery, availability: 'all' },
                  }));
                  window.location.hash = 'phototheque';
                  void search.people(people.map(person => person.person_id));
                }} />
            )}
            {section === 'dossiers' && (
              <FolderTree viewportRef={viewport} readDetails={readDetails} loadThumbnail={loadThumbnail}
                loadPreview={loadPreview} importRevision={importRevision} onIndexed={onFoldersIndexed} />
            )}
            {section === 'indexation' && indexing}
            {section === 'parametres' && settings}
          </section>

          <aside id="photo-details" aria-label="Détails de la photo" hidden={!showDetails} className="library-details">
            <div className="library-details-header">
              <h2 className="text-lg font-semibold">Détails</h2>
              <ActionButton size="sm" aria-label="Fermer les détails" aria-keyshortcuts="Escape"
                onClick={closeDetails}>Fermer</ActionButton>
            </div>
            {context.selection.size > 1 ? (
              <p>{context.selection.size.toLocaleString('fr')} photos sélectionnées</p>
            ) : selected ? (
              <>
                <header className="grid gap-1">
                  <h3 className="font-semibold">{details?.photo_id === selected.id ? details.name : selected.title}</h3>
                  <p className="library-muted text-sm">{availabilityLabels[selected.availability]}</p>
                </header>
                {details?.photo_id === selected.id ? (
                  <>
                    <dl>
                      <div className="library-detail-section">
                        <dt className="font-semibold">Appareil</dt>
                        <dd className="library-muted">{details.model || 'Non renseigné'}</dd>
                      </div>
                      <div className="library-detail-section">
                        <dt className="font-semibold">Mots-clés importés</dt>
                        <dd className="flex flex-wrap gap-2">
                          {details.imported_keywords.length ? details.imported_keywords.map((word) => (
                            <ActionButton key={word} size="sm" className="detail-chip"
                              aria-label={`Filtrer par le mot-clé exact ${word}`}
                              onClick={() => filterByKeyword(word)}>{word}</ActionButton>
                          )) : <span className="library-muted">Aucun</span>}
                        </dd>
                      </div>
                    </dl>
                    <PersonalTags key={details.photo_id} tags={details.personal_keywords}
                      onChange={(tag, add) => saveAnnotation(updatePersonalTag(details.photo_id, details.annotation_revision, tag, add))}
                      onFilter={filterByKeyword} />
                    <PersonalText key={details.photo_id + '-text'} text={details.personal_text}
                      onSave={(value) => saveAnnotation(updatePersonalText(details.photo_id, details.annotation_revision, value))} />
                  </>
                ) : searching && !viewer && (
                  <p className="library-detail-section library-muted" role="status">
                    {detailState ? 'Fiche indisponible.' : 'Chargement de la fiche…'}
                  </p>
                )}
                <footer className="library-detail-section justify-items-start">
                  <ActionButton variant="primary" onClick={() => openViewer(visible.indexOf(selected))}>
                    Ouvrir la visionneuse
                  </ActionButton>
                </footer>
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
