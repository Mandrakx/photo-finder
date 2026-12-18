const fields = [
  ['takenAt', 'Date de prise de vue'],
  ['utcOffset', 'Décalage horaire'],
  ['camera', 'Appareil'],
  ['lens', 'Objectif'],
  ['aperture', 'Ouverture'],
  ['shutterSpeed', 'Vitesse'],
  ['iso', 'Sensibilité ISO'],
  ['orientation', 'Orientation'],
  ['gps', 'Coordonnées GPS'],
  ['place', 'Lieu'],
  ['keywords', 'Mots-clés'],
] as const;

const origins = [
  ['corrected', 'Corrigée'],
  ['suggested', 'Suggérée'],
  ['extracted', 'Extraite'],
  ['fileDate', 'Date du fichier (secours)'],
] as const;

type Field = typeof fields[number][0];
type Origin = typeof origins[number][0];
type Values = Readonly<Partial<Record<Exclude<Origin, 'fileDate'>, string>>>;

export type ReaderMetadata = Readonly<
  Partial<Record<Exclude<Field, 'takenAt'>, Values>> & {
    takenAt?: Values & { fileDate?: string };
  }
>;

export function PhotoMetadata({ metadata, personalKeywords, personalText, regions }: {
  metadata?: ReaderMetadata;
  personalKeywords?: readonly string[];
  personalText?: string | null;
  regions?: readonly Readonly<{ note: string }>[];
}) {
  const present: { label: string; values: { origin: Origin; provenance: string; value: string }[] }[] = [];
  const absent: string[] = [];
  for (const [field, label] of fields) {
    const entry = metadata?.[field];
    const values = origins.flatMap(([origin, provenance]) => {
      const value = origin === 'fileDate'
        ? (field === 'takenAt' && !entry?.extracted?.trim() ? metadata?.takenAt?.fileDate : undefined)
        : entry?.[origin];
      return value?.trim() ? [{ origin, provenance, value }] : [];
    });
    if (values.length) present.push({ label, values });
    else absent.push(label);
  }

  return (
    <>
      {(present.length > 0 || personalKeywords || personalText !== undefined) && (
        <dl className="viewer-metadata-list">
          {present.map(({ label, values }) => (
            <div key={label}>
              <dt>{label}</dt>
              {values.map(({ origin, provenance, value }) => (
                <dd key={origin} className="viewer-metadata-value">
                  <span>{value}</span>
                  <span className="viewer-provenance">{provenance}</span>
                </dd>
              ))}
            </div>
          ))}
          {personalKeywords && (
            <div>
              <dt>Tags personnels</dt>
              <dd>{personalKeywords.length ? personalKeywords.join(', ') : 'Aucun'}</dd>
            </div>
          )}
          {personalText !== undefined && (
            <div>
              <dt>Texte personnel</dt>
              <dd className="whitespace-pre-wrap">{personalText || 'Aucun'}</dd>
            </div>
          )}
        </dl>
      )}
      {!!regions?.length && (
        <div className="mt-4">
          <h4 className="font-semibold">Notes sur les zones</h4>
          <ol className="list-decimal space-y-1 pl-5">
            {regions.map(({ note }, index) => (
              <li className="whitespace-pre-wrap" key={index} data-viewer-region={`note-${index}`} tabIndex={0}>{note}</li>
            ))}
          </ol>
        </div>
      )}
      {absent.length > 0 && (
        <details className="viewer-metadata-absent">
          <summary className="font-semibold">Champs absents ({absent.length})</summary>
          <dl className="viewer-metadata-list">
            {absent.map((label) => (
              <div key={label}>
                <dt>{label}</dt>
                <dd className="library-muted">Absente</dd>
              </div>
            ))}
          </dl>
        </details>
      )}
    </>
  );
}
