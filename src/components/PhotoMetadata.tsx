import { Fragment } from 'react';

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

export function PhotoMetadata({ metadata }: { metadata?: ReaderMetadata }) {
  return (
    <section
      id="viewer-metadata"
      className="viewer-metadata"
      aria-labelledby="viewer-metadata-title"
      tabIndex={0}
    >
      <h3 id="viewer-metadata-title" className="font-semibold">Métadonnées</h3>
      <dl>
        {fields.map(([field, label]) => {
          const entry = metadata?.[field];
          const present = origins.flatMap(([origin, provenance]) => {
            const value = origin === 'fileDate'
              ? (field === 'takenAt' && !entry?.extracted?.trim() ? metadata?.takenAt?.fileDate : undefined)
              : entry?.[origin];
            return value?.trim() ? [{ origin, provenance, value }] : [];
          });
          return (
            <Fragment key={field}>
              <dt>{label}</dt>
              {present.length ? present.map(({ origin, provenance, value }) => (
                <dd key={origin}>
                  {value} <span className="library-muted">({provenance})</span>
                </dd>
              )) : <dd className="library-muted">Absente</dd>}
            </Fragment>
          );
        })}
      </dl>
    </section>
  );
}
