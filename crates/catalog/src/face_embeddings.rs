use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::time::{Duration, Instant};

use rusqlite::{functions::FunctionFlags, Connection, OptionalExtension, Result};
use sha2::{Digest, Sha256};

use crate::{CatalogReader, CatalogWriter, FileLocation};

/// Entrée d’alignement dans le repère normalisé de l’aperçu orienté.
#[derive(Debug, PartialEq)]
pub struct PendingFaceRegion {
    pub face_id: String,
    /// Ordre YuNet et SCRFD : œil droit, œil gauche, nez, bouche droite, bouche gauche.
    pub landmarks: [[f64; 2]; 5],
}

fn face_landmarks(json: &str) -> Option<[[f64; 2]; 5]> {
    let points: serde_json::Value = serde_json::from_str(json).ok()?;
    let mut result = [[0.0; 2]; 5];
    for (point, name) in
        result
            .iter_mut()
            .zip(["right_eye", "left_eye", "nose", "right_mouth", "left_mouth"])
    {
        *point = [points[name]["x"].as_f64()?, points[name]["y"].as_f64()?];
    }
    Some(result)
}

// Une nouvelle génération est nécessaire si le détecteur, les poids ou l’alignement changent.
pub const GENERATION: &str = "yunet-2023mar/sface-2021dec/0ba9fbfa01b5270c96627c4ef784da859931e02f04419c829e83484087c34e79/opencv-alignCrop-bgr-v1";
const THRESHOLD: f64 = 0.6926433019820208;
const MARGIN: f64 = 0.509485483506866;

pub(crate) fn register_cosine(db: &Connection) -> Result<()> {
    db.create_scalar_function(
        "sface_cosine",
        2,
        FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| {
            let left = ctx.get_raw(0).as_blob()?;
            let right = ctx.get_raw(1).as_blob()?;
            let values = |bytes: [u8; 4]| f64::from(f32::from_le_bytes(bytes));
            let (mut dot, mut left_norm, mut right_norm) = (0.0, 0.0, 0.0);
            for (a, b) in left.as_chunks::<4>().0.iter().zip(right.as_chunks::<4>().0) {
                let (a, b) = (values(*a), values(*b));
                dot += a * b;
                left_norm += a * a;
                right_norm += b * b;
            }
            Ok(dot / (left_norm * right_norm).sqrt())
        },
    )
}

impl CatalogWriter {
    /// Conserve le premier vecteur ArcFace publié pour ce cadre, ces poids et cet alignement.
    pub fn store_arcface_embedding(
        &mut self,
        face_id: &str,
        detector_version: &str,
        weights_sha256: &[u8; 32],
        alignment_version: &str,
        vector: &[f32; 512],
    ) -> Result<()> {
        self.write(|db| {
            store_arcface_embedding(
                db,
                face_id,
                detector_version,
                weights_sha256,
                alignment_version,
                vector,
            )
        })
    }

    /// Conserve une séparation manuelle entre deux cadres, indépendamment des empreintes.
    pub fn separate_faces(&mut self, left: &str, right: &str) -> Result<()> {
        self.write(|tx| {
            tx.execute(
                "INSERT INTO face_separations (first_face_id,second_face_id)
                 VALUES (min(?1,?2),max(?1,?2))
                 ON CONFLICT (first_face_id,second_face_id) DO NOTHING",
                (left, right),
            )?;
            Ok(())
        })
    }

    /// Publie le résultat SFace d’une zone YuNet encore courante. Un rejeu garde le premier vecteur.
    pub fn store_sface_embedding(&mut self, face_id: &str, vector: &[f32; 128]) -> Result<()> {
        self.write(|tx| insert_embedding(tx, face_id, vector))
    }
}

pub const ARCFACE_ALIGNMENT: &str = "arcface-112-rgb-similarity-v1";

pub(crate) fn store_arcface_embedding(
    tx: &Connection,
    face_id: &str,
    detector_version: &str,
    weights_sha256: &[u8; 32],
    alignment_version: &str,
    vector: &[f32; 512],
) -> Result<()> {
    if vector.iter().any(|v| !v.is_finite()) || vector.iter().all(|v| *v == 0.0) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let bytes: Vec<u8> = vector.iter().flat_map(|v| v.to_le_bytes()).collect();
    let current: String = tx.query_row(
        "SELECT face_id FROM visible_face_regions
                 WHERE face_id=?1 AND model_id='scrfd' AND model_version=?2",
        (face_id, detector_version),
        |row| row.get(0),
    )?;
    tx.execute(
        "INSERT INTO arcface_embeddings (face_id,weights_sha256,alignment_version,vector)
                 VALUES (?1,?2,?3,?4)
                 ON CONFLICT (face_id,weights_sha256,alignment_version) DO NOTHING",
        (current, &weights_sha256[..], alignment_version, bytes),
    )?;
    Ok(())
}

pub(crate) fn insert_embedding(tx: &Connection, face_id: &str, vector: &[f32; 128]) -> Result<()> {
    if vector.iter().any(|v| !v.is_finite()) || vector.iter().all(|v| *v == 0.0) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let bytes: Vec<u8> = vector.iter().flat_map(|v| v.to_le_bytes()).collect();
    let current: String = tx.query_row(
        "SELECT face_id FROM current_face_regions WHERE face_id=?1
                 AND model_id='yunet' AND model_version='2023mar'",
        [face_id],
        |row| row.get(0),
    )?;
    let inserted = tx.execute(
        "INSERT INTO face_embeddings VALUES (?1,?2,?3)
                 ON CONFLICT (face_id,generation) DO NOTHING",
        (&current, GENERATION, &bytes),
    )?;
    if inserted == 1 {
        // Un lot encore actif découvrira cette cible à sa prochaine lecture.
        tx.execute(
            "UPDATE background_jobs SET state='queued', sequence=sequence+1, total=NULL
             WHERE operation='face-match' AND state='completed' AND configuration=?2
               AND target_id IN (
                   SELECT ref.face_id FROM visible_face_regions ref
                   JOIN confirmed_face_people USING(face_id)
                   JOIN visible_face_regions target ON target.face_id=?1
                   WHERE ref.photo_id<>target.photo_id
                     AND NOT EXISTS (SELECT 1 FROM confirmed_face_people WHERE face_id=?1)
               )",
            (&current, GENERATION),
        )?;
    }
    Ok(())
}

fn pending_regions(db: &Connection, file: &FileLocation) -> Result<Vec<PendingFaceRegion>> {
    let mut query = db.prepare(
        "SELECT r.face_id, box.value -> 'landmarks'
                 FROM analyses a JOIN json_each(a.payload_json,'$.faces') box
                 JOIN visible_face_regions r ON r.content_id=a.content_id
                   AND r.model_id=a.model_id AND r.model_version=a.model_version
                   AND r.detection_index=box.key
                 WHERE a.kind='faces' AND a.model_id='yunet' AND a.model_version='2023mar'
                   AND r.photo_id=?1 AND r.file_id=?2 AND r.file_revision=?3 AND r.content_id=?4
                   AND NOT EXISTS (SELECT 1 FROM face_embeddings e
                                   WHERE e.face_id=r.face_id AND e.generation=?5)
                 ORDER BY r.detection_index",
    )?;
    let mut rows = query.query((
        &file.photo_id,
        &file.file_id,
        file.revision,
        &file.content_id,
        GENERATION,
    ))?;
    let mut pending = Vec::new();
    while let Some(row) = rows.next()? {
        let json: Option<String> = row.get(1)?;
        if let Some(landmarks) = json.as_deref().and_then(face_landmarks) {
            pending.push(PendingFaceRegion {
                face_id: row.get(0)?,
                landmarks,
            });
        }
    }
    Ok(pending)
}

// La publication YuNet et la demande de calcul partagent la transaction.
pub(crate) fn enqueue_pending(db: &Connection, file: &FileLocation) -> Result<()> {
    let count = pending_regions(db, file)?.len();
    if count > 0 {
        db.execute(
            "INSERT INTO background_jobs
             (job_id, source_id, operation, target_id, target_revision, configuration, stage, total)
             VALUES (lower(hex(randomblob(16))), ?1, 'sface', ?2, ?3, ?4, 'analysis', ?5)
             ON CONFLICT (source_id, operation, target_id, target_revision, configuration)
             DO NOTHING",
            (
                &file.source_id,
                &file.file_id,
                file.revision,
                GENERATION,
                count,
            ),
        )?;
    }
    Ok(())
}

pub(crate) fn candidate_person(
    db: &Connection,
    face_id: &str,
) -> Result<Option<crate::ConfirmedPerson>> {
    db.query_row(
        include_str!("statements/sface_candidate.sql"),
        (face_id, GENERATION, THRESHOLD, MARGIN),
        |row| {
            Ok(crate::ConfirmedPerson {
                person_id: row.get(0)?,
                display_name: row.get(1)?,
            })
        },
    )
    .optional()
}

#[derive(Debug, serde::Serialize)]
pub struct FaceReviewItem {
    pub photo_id: String,
    pub face_id: String,
    pub detection_index: usize,
    pub display_name: String,
    pub name: String,
}

#[derive(Debug, serde::Serialize)]
pub struct FaceGroupMember {
    pub face_id: String,
    pub detection_index: usize,
    pub name: String,
    #[serde(flatten)]
    pub portrait: crate::FacePortrait,
}

fn read_face_portrait(row: &rusqlite::Row<'_>) -> Result<FaceGroupMember> {
    let path: String = row.get(2)?;
    Ok(FaceGroupMember {
        face_id: row.get(7)?,
        detection_index: row.get(1)?,
        name: path.rsplit('/').next().unwrap_or(&path).to_owned(),
        portrait: crate::FacePortrait {
            photo_id: row.get(0)?,
            x: row.get(3)?,
            y: row.get(4)?,
            width: row.get(5)?,
            height: row.get(6)?,
        },
    })
}

impl CatalogReader {
    pub fn confirmed_group_portraits(&mut self, person_id: &str) -> Result<Vec<FaceGroupMember>> {
        self.snapshot(|db| {
            let mut query = db.prepare(
                "SELECT r.photo_id,r.detection_index,f.relative_path,r.x,r.y,r.width,r.height,r.face_id
                 FROM confirmed_face_people c JOIN face_regions r USING(face_id)
                 JOIN gallery_primary_file g USING(photo_id,file_id,file_revision)
                 JOIN files f USING(file_id,content_id)
                 WHERE c.person_id=?1 ORDER BY f.relative_path,r.detection_index,r.face_id",
            )?;
            let rows = query.query_map([person_id], read_face_portrait)?;
            rows.collect()
        })
    }

    /// Portraits et fichiers de la même révision que les groupes publiés.
    pub fn unknown_group_portraits(&mut self) -> Result<Option<Vec<Vec<FaceGroupMember>>>> {
        self.snapshot(|db| {
            let Some(groups) = current_published_groups(db)? else {
                return Ok(None);
            };
            let mut query = db.prepare(
                "SELECT r.photo_id,r.detection_index,f.relative_path,r.x,r.y,r.width,r.height,r.face_id
                 FROM face_regions r JOIN files f USING(file_id) WHERE r.face_id=?1",
            )?;
            let mut portraits = Vec::with_capacity(groups.len());
            for group in groups {
                let mut members = Vec::with_capacity(group.len());
                for face_id in group {
                    let member = query.query_row([face_id], read_face_portrait)?;
                    members.push(member);
                }
                portraits.push(members);
            }
            Ok(Some(portraits))
        })
    }

    pub fn face_review_items(&mut self) -> Result<Vec<FaceReviewItem>> {
        self.snapshot(|db| {
            let mut query = db.prepare(include_str!("statements/sface_candidate.sql"))?;
            let rows = query.query_map((None::<&str>, GENERATION, THRESHOLD, MARGIN), |row| {
                let relative: String = row.get(5)?;
                Ok(FaceReviewItem {
                    display_name: row.get(1)?,
                    photo_id: row.get(2)?,
                    face_id: row.get(3)?,
                    detection_index: row.get(4)?,
                    name: relative.rsplit('/').next().unwrap_or(&relative).to_owned(),
                })
            })?;
            rows.collect()
        })
    }

    pub fn arcface_region(
        &mut self,
        file: &FileLocation,
        face_id: &str,
        detector: &str,
    ) -> Result<Option<PendingFaceRegion>> {
        self.snapshot(|db| {
            let landmarks: Option<String> = db
                .query_row(
                    "SELECT box.value -> 'landmarks' FROM visible_face_regions r
                 JOIN analyses a ON a.content_id=r.content_id AND a.kind='faces'
                   AND a.model_id=r.model_id AND a.model_version=r.model_version
                 JOIN json_each(a.payload_json,'$.faces') box ON box.key=r.detection_index
                 WHERE r.face_id=?1 AND r.model_id='scrfd' AND r.model_version=?2
                   AND r.file_id=?3 AND r.file_revision=?4 AND r.content_id=?5",
                    (
                        face_id,
                        detector,
                        &file.file_id,
                        file.revision,
                        &file.content_id,
                    ),
                    |row| row.get(0),
                )
                .optional()?
                .flatten();
            Ok(landmarks
                .as_deref()
                .and_then(face_landmarks)
                .map(|landmarks| PendingFaceRegion {
                    face_id: face_id.into(),
                    landmarks,
                }))
        })
    }

    /// Reprend une révision précise, même après réouverture du catalogue.
    pub fn pending_sface_regions(&mut self, file: &FileLocation) -> Result<Vec<PendingFaceRegion>> {
        self.snapshot(|db| pending_regions(db, file))
    }

    /// None tant que le résultat publié ne correspond pas aux entrées courantes.
    pub fn completed_unknown_face_groups(&mut self) -> Result<Option<Vec<Vec<String>>>> {
        self.snapshot(|db| current_published_groups(db))
    }

    pub fn unknown_groups_pending(&mut self) -> Result<bool> {
        self.snapshot(|db| {
            if !has_unknown_faces(db)? {
                return Ok(false);
            }
            let published: Option<Vec<u8>> = db
                .query_row(
                    "SELECT input_signature FROM unknown_face_group_result WHERE singleton=1",
                    [],
                    |row| row.get(0),
                )
                .optional()?;
            match published {
                None => Ok(true),
                Some(signature) => Ok(grouping_inputs(db, |_, _, _| {}, |_, _| {})?.1 != signature),
            }
        })
    }

    /// Proposition expérimentale CK pour un cadre. Le catalogue ne confirme jamais ce résultat.
    pub fn sface_candidate(&mut self, face_id: &str) -> Result<Option<String>> {
        self.snapshot(|tx| Ok(candidate_person(tx, face_id)?.map(|person| person.person_id)))
    }
}

/// Regroupe les cadres demandés dans un même instantané, par blocs de 128 cadres.
impl CatalogReader {
    pub fn unknown_face_groups(&mut self, face_ids: &[String]) -> Result<Vec<Vec<String>>> {
        let mut ordered = face_ids.to_vec();
        ordered.sort_unstable();
        ordered.dedup();
        let pages = group_pages(&ordered)?;
        self.snapshot(|db| {
            let mut neighbors = Neighbors::new();
            for (index, left) in pages.iter().enumerate() {
                for right in &pages[index..] {
                    collect_block(db, left, right, &mut neighbors)?;
                }
            }
            Ok(finish_groups(neighbors))
        })
    }
}

// Tous les scores retenus sont positifs. Les bits IEEE préservent leur ordre
// et leur valeur exacte lors du passage dans le point de reprise JSON.
type Neighbors = BTreeMap<String, Vec<(String, u64)>>;
const PAGE_SIZE: usize = 128;
const MAX_NEIGHBORS: usize = 8;

fn group_pages(ids: &[String]) -> Result<Vec<String>> {
    ids.chunks(PAGE_SIZE)
        .map(|page| serde_json::to_string(page).map_err(|_| rusqlite::Error::InvalidQuery))
        .collect()
}

fn collect_block(
    db: &Connection,
    left: &str,
    right: &str,
    neighbors: &mut Neighbors,
) -> Result<()> {
    let mut query = db.prepare_cached(include_str!("statements/unknown_face_neighbors.sql"))?;
    let mut rows = query.query((left, GENERATION, THRESHOLD, right))?;
    while let Some(row) = rows.next()? {
        let list = neighbors.entry(row.get(0)?).or_default();
        if let Some(other) = row.get::<_, Option<String>>(1)? {
            list.push((other, row.get::<_, f64>(2)?.to_bits()));
            list.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            list.truncate(MAX_NEIGHBORS);
        }
    }
    Ok(())
}

fn finish_groups(neighbors: Neighbors) -> Vec<Vec<String>> {
    // Une paire doit figurer dans les deux voisinages. Commencer par les plus proches.
    let mutual = |a: &str, b: &str| neighbors[b].iter().any(|(id, _)| id == a);
    let mut edges = Vec::new();
    for (face, list) in &neighbors {
        for (other, score) in list {
            if face < other && mutual(face, other) {
                edges.push((*score, face, other));
            }
        }
    }
    edges.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| (a.1, a.2).cmp(&(b.1, b.2))));
    let mut groups: Vec<Vec<&String>> = neighbors.keys().map(|id| vec![id]).collect();
    let mut membership: HashMap<_, _> = neighbors
        .keys()
        .enumerate()
        .map(|(index, id)| (id, index))
        .collect();
    for (_, left, right) in edges {
        let (a, b) = (membership[left], membership[right]);
        if a != b
            && groups[a]
                .iter()
                .all(|x| groups[b].iter().all(|y| mutual(x, y) && mutual(y, x)))
        {
            let first = a.min(b);
            let members = std::mem::take(&mut groups[a.max(b)]);
            for id in &members {
                membership.insert(id, first);
            }
            groups[first].extend(members);
        }
    }
    groups
        .into_iter()
        .filter(|group| !group.is_empty())
        .map(|mut group| {
            group.sort_unstable();
            group.into_iter().cloned().collect()
        })
        .collect()
}

// Lie la progression aux entrées effectivement utilisées par le calcul. Une
// correction intervenue pendant la fermeture doit invalider le voisinage.
fn grouping_inputs(
    db: &Connection,
    mut face: impl FnMut(&str, &str, Option<&[u8]>),
    mut separation: impl FnMut(&str, &str),
) -> Result<(usize, Vec<u8>)> {
    let mut hash = Sha256::new();
    let mut field = |value: &[u8]| {
        hash.update((value.len() as u64).to_le_bytes());
        hash.update(value);
    };
    field(GENERATION.as_bytes());
    field(&THRESHOLD.to_bits().to_le_bytes());
    let mut query = db.prepare(
        "SELECT r.face_id,r.photo_id,e.vector FROM visible_face_regions r
         LEFT JOIN face_embeddings e ON e.face_id=r.face_id AND e.generation=?1
         WHERE NOT EXISTS (SELECT 1 FROM confirmed_face_people c WHERE c.face_id=r.face_id)
         ORDER BY r.face_id",
    )?;
    let mut rows = query.query([GENERATION])?;
    let mut count = 0;
    while let Some(row) = rows.next()? {
        let id = row.get_ref(0)?.as_str()?;
        let photo = row.get_ref(1)?.as_str()?;
        let vector = row.get_ref(2)?.as_blob_or_null()?;
        field(id.as_bytes());
        field(photo.as_bytes());
        field(vector.unwrap_or_default());
        face(id, photo, vector);
        count += 1;
    }
    field(b"");
    let mut pairs = db.prepare(
        "SELECT first_face_id,second_face_id FROM face_separations
                                ORDER BY first_face_id,second_face_id",
    )?;
    let mut rows = pairs.query([])?;
    while let Some(row) = rows.next()? {
        let first = row.get_ref(0)?.as_str()?;
        let second = row.get_ref(1)?.as_str()?;
        field(first.as_bytes());
        field(second.as_bytes());
        separation(first, second);
    }
    Ok((count, hash.finalize().to_vec()))
}

fn has_unknown_faces(db: &Connection) -> Result<bool> {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM visible_face_regions r WHERE NOT EXISTS
            (SELECT 1 FROM confirmed_face_people c WHERE c.face_id=r.face_id))",
        [],
        |row| row.get(0),
    )
}

fn current_published_groups(db: &Connection) -> Result<Option<Vec<Vec<String>>>> {
    let published: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM unknown_face_group_result WHERE singleton=1)",
        [],
        |row| row.get(0),
    )?;
    if !published {
        return Ok((!has_unknown_faces(db)?).then(Vec::new));
    }
    let (count, signature) = grouping_inputs(db, |_, _, _| {}, |_, _| {})?;
    if count == 0 {
        return Ok(Some(Vec::new()));
    }
    published_groups(db, &signature)
}

fn published_groups(db: &Connection, signature: &[u8]) -> Result<Option<Vec<Vec<String>>>> {
    let json: Option<String> = db.query_row(
        "SELECT groups_json FROM unknown_face_group_result WHERE singleton=1 AND input_signature=?1",
        [signature], |r| r.get(0)).optional()?;
    json.map(|s| serde_json::from_str(&s).map_err(|_| rusqlite::Error::InvalidQuery))
        .transpose()
}

struct GroupFace {
    id: String,
    photo: usize,
    vector: Option<Box<[f64; 128]>>,
    norm: f64,
    fingerprint: [u64; 4],
}

impl GroupFace {
    fn new(id: &str, photo_id: &str, photo: usize, bytes: Option<&[u8]>) -> Self {
        let mut hash = Sha256::new();
        hash.update((photo_id.len() as u64).to_le_bytes());
        hash.update(photo_id.as_bytes());
        hash.update(bytes.unwrap_or_default());
        let hash = hash.finalize();
        let fingerprint = std::array::from_fn(|i| {
            u64::from_le_bytes(hash[8 * i..8 * (i + 1)].try_into().unwrap())
        });
        let vector = bytes.map(|bytes| {
            let bytes = bytes.as_chunks::<4>().0;
            Box::new(std::array::from_fn(|i| {
                f64::from(f32::from_le_bytes(bytes[i]))
            }))
        });
        let norm = vector
            .as_ref()
            .map_or(0.0, |vector| vector.iter().map(|x| x * x).sum());
        Self {
            id: id.into(),
            photo,
            vector,
            norm,
            fingerprint,
        }
    }
}

#[derive(Clone, Copy, PartialEq, serde::Deserialize, serde::Serialize)]
enum NeighborUpdate {
    All,
    AddedFaces,
    Complete,
}

impl NeighborUpdate {
    fn needs(self, other_changed: bool) -> bool {
        self == Self::All || (self == Self::AddedFaces && other_changed)
    }
}

#[derive(serde::Deserialize, serde::Serialize)]
struct FaceProgress {
    id: String,
    fingerprint: [u64; 4],
    changed: bool,
    update: NeighborUpdate,
    // Les indices suivent l’ordre des identifiants. Le classement reste celui du SQL.
    neighbors: Vec<(usize, u64)>,
}

impl FaceProgress {
    fn new(face: &GroupFace) -> Self {
        Self {
            id: face.id.clone(),
            fingerprint: face.fingerprint,
            changed: face.vector.is_some(),
            update: if face.vector.is_some() {
                NeighborUpdate::All
            } else {
                NeighborUpdate::Complete
            },
            neighbors: Vec::new(),
        }
    }

    fn keep(&mut self, other: usize, score: u64) {
        let rank = self
            .neighbors
            .partition_point(|&(id, bits)| bits > score || (bits == score && id < other));
        if rank < MAX_NEIGHBORS {
            self.neighbors.truncate(MAX_NEIGHBORS - 1);
            self.neighbors.insert(rank, (other, score));
        }
    }
}

type Separations = Vec<(String, String)>;

// Le préfixe distingue le nouveau JSON sans modifier le schéma SQLite ni la
// signature publique. Une ancienne version peut reconstruire ce cache.
const PROGRESS_PREFIX: &[u8] = b"U06.5\0";

#[derive(Default, serde::Deserialize, serde::Serialize)]
struct GroupProgress {
    faces: Vec<FaceProgress>,
    separations: Separations,
}

impl GroupProgress {
    fn revised(self, faces: &[GroupFace], separations: Separations) -> Self {
        let mut old_to_new = vec![None; self.faces.len()];
        let retained: Vec<_> = faces
            .iter()
            .enumerate()
            .map(|(index, face)| {
                let old = self
                    .faces
                    .binary_search_by(|old| old.id.cmp(&face.id))
                    .ok()?;
                if self.faces[old].fingerprint != face.fingerprint {
                    return None;
                }
                old_to_new[old] = Some(index);
                Some(old)
            })
            .collect();
        let has_additions = faces
            .iter()
            .zip(&retained)
            .any(|(face, previous)| face.vector.is_some() && previous.is_none());
        let mut old: Vec<_> = self.faces.into_iter().map(Some).collect();
        let mut progress = Vec::with_capacity(faces.len());
        for (face, retained) in faces.iter().zip(retained) {
            let Some(mut saved) = retained.map(|index| old[index].take().unwrap()) else {
                progress.push(FaceProgress::new(face));
                continue;
            };
            saved.changed = false;
            if saved.update != NeighborUpdate::Complete
                || saved
                    .neighbors
                    .iter()
                    .any(|&(index, _)| old_to_new[index].is_none())
            {
                // Il faut retrouver le meilleur voisin hors du top 8 précédent.
                saved.neighbors.clear();
                saved.update = NeighborUpdate::All;
            } else {
                for (index, _) in &mut saved.neighbors {
                    *index = old_to_new[*index].unwrap();
                }
                if has_additions && face.vector.is_some() {
                    saved.update = NeighborUpdate::AddedFaces;
                }
            }
            progress.push(saved);
        }

        // Une séparation modifiée ne change le classement que de ses deux extrémités.
        let old_pairs: BTreeSet<_> = self.separations.iter().collect();
        let new_pairs: BTreeSet<_> = separations.iter().collect();
        for (first, second) in old_pairs.symmetric_difference(&new_pairs).copied() {
            for id in [first, second] {
                if let Ok(index) = faces.binary_search_by(|face| face.id.cmp(id)) {
                    if faces[index].vector.is_some() {
                        progress[index].neighbors.clear();
                        progress[index].update = NeighborUpdate::All;
                    }
                }
            }
        }
        Self {
            faces: progress,
            separations,
        }
    }

    fn from_legacy(
        faces: &[GroupFace],
        separations: Separations,
        left: usize,
        saved: Neighbors,
    ) -> Self {
        let mut progress = Vec::with_capacity(faces.len());
        for (index, face) in faces.iter().enumerate() {
            let mut entry = FaceProgress::new(face);
            if let Some(neighbors) = saved.get(&face.id) {
                entry.neighbors = neighbors
                    .iter()
                    .map(|(id, score)| {
                        let other = faces.binary_search_by(|face| face.id.cmp(id)).unwrap();
                        (other, *score)
                    })
                    .collect();
            }
            if index / PAGE_SIZE < left {
                entry.update = NeighborUpdate::Complete;
            }
            progress.push(entry);
        }
        Self {
            faces: progress,
            separations,
        }
    }

    fn to_neighbors(&self) -> Neighbors {
        self.faces
            .iter()
            .map(|entry| {
                let neighbors = entry
                    .neighbors
                    .iter()
                    .map(|&(other, score)| (self.faces[other].id.clone(), score));
                (entry.id.clone(), neighbors.collect())
            })
            .collect()
    }
}

#[derive(Default)]
struct GroupPage {
    has_full_updates: bool,
    has_addition_updates: bool,
    has_changed_faces: bool,
}

impl GroupPage {
    fn new(faces: &[FaceProgress]) -> Self {
        Self {
            has_full_updates: faces.iter().any(|face| face.update == NeighborUpdate::All),
            has_addition_updates: faces
                .iter()
                .any(|face| face.update == NeighborUpdate::AddedFaces),
            has_changed_faces: faces.iter().any(|face| face.changed),
        }
    }

    fn needs(&self, other: &Self) -> bool {
        self.has_full_updates || (self.has_addition_updates && other.has_changed_faces)
    }
}

fn collect_memory_block(
    faces: &[GroupFace],
    progress: &mut [FaceProgress],
    separated: &[Vec<usize>],
    left: usize,
    right: usize,
) {
    let right_start = right * PAGE_SIZE;
    let right_end = (right_start + PAGE_SIZE).min(faces.len());
    let left_start = left * PAGE_SIZE;
    for i in left_start..(left_start + PAGE_SIZE).min(faces.len()) {
        let Some(vector_a) = &faces[i].vector else {
            continue;
        };
        let row = progress[i].update;
        let changed = progress[i].changed;
        for j in right_start.max(i + 1)..right_end {
            let into_left = row.needs(progress[j].changed);
            let into_right = progress[j].update.needs(changed);
            if !(into_left || into_right) || faces[i].photo == faces[j].photo {
                continue;
            }
            let Some(vector_b) = &faces[j].vector else {
                continue;
            };
            let dot: f64 = vector_a
                .iter()
                .zip(vector_b.iter())
                .map(|(a, b)| a * b)
                .sum();
            let score = dot / (faces[i].norm * faces[j].norm).sqrt();
            if score >= THRESHOLD && !separated[i].contains(&j) {
                if into_left {
                    progress[i].keep(j, score.to_bits());
                }
                if into_right {
                    progress[j].keep(i, score.to_bits());
                }
            }
        }
    }
}

fn read_group_progress(
    db: &Connection,
    faces: &[GroupFace],
    separations: Separations,
    signature: &[u8],
    checkpoint_prefix: &[u8],
) -> Result<(usize, usize, GroupProgress)> {
    let saved = db
        .query_row(
            "SELECT input_signature,left_page,right_page,neighbors FROM unknown_group_progress
         WHERE singleton=1",
            [],
            |row| {
                Ok((
                    row.get::<_, Vec<u8>>(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get::<_, String>(3)?,
                ))
            },
        )
        .optional()?;
    if let Some((previous_signature, left, right, json)) = saved {
        if let Some(previous_signature) = previous_signature.strip_prefix(checkpoint_prefix) {
            let progress: GroupProgress =
                serde_json::from_str(&json).map_err(|_| rusqlite::Error::InvalidQuery)?;
            return Ok(if previous_signature == signature {
                (left, right, progress)
            } else {
                (0, 0, progress.revised(faces, separations))
            });
        }
        if previous_signature == signature {
            let neighbors =
                serde_json::from_str(&json).map_err(|_| rusqlite::Error::InvalidQuery)?;
            return Ok((
                left,
                right,
                GroupProgress::from_legacy(faces, separations, left, neighbors),
            ));
        }
    }
    Ok((0, 0, GroupProgress::default().revised(faces, separations)))
}

impl CatalogWriter {
    /// Traite un lot borné de blocs en mémoire. Le curseur et le voisinage
    /// partagent un point de reprise transactionnel. Some contient le résultat complet.
    pub fn advance_unknown_face_groups(&mut self) -> Result<Option<Vec<Vec<String>>>> {
        self.write(|db| {
            let mut faces = Vec::new();
            let mut separations = Vec::new();
            let mut photos = HashMap::new();
            let (_, signature) = grouping_inputs(
                db,
                |id, photo, vector| {
                    let next = photos.len();
                    let index = *photos.entry(photo.to_owned()).or_insert(next);
                    faces.push(GroupFace::new(id, photo, index, vector));
                },
                |first, second| separations.push((first.into(), second.into())),
            )?;
            if let Some(groups) = published_groups(db, &signature)? {
                return Ok(Some(groups));
            }

            let mut separated = vec![Vec::new(); faces.len()];
            for (first, second) in &separations {
                if let (Ok(i), Ok(j)) = (
                    faces.binary_search_by(|face| face.id.cmp(first)),
                    faces.binary_search_by(|face| face.id.cmp(second)),
                ) {
                    separated[i].push(j);
                }
            }
            // Une variation du seuil ou de la génération invalide aussi les scores réutilisés.
            let checkpoint_prefix = [
                PROGRESS_PREFIX,
                GENERATION.as_bytes(),
                &THRESHOLD.to_le_bytes(),
                &(MAX_NEIGHBORS as u64).to_le_bytes(),
            ]
            .concat();
            let (mut left, mut right, mut progress) =
                read_group_progress(db, &faces, separations, &signature, &checkpoint_prefix)?;
            let pages: Vec<_> = progress
                .faces
                .chunks(PAGE_SIZE)
                .map(GroupPage::new)
                .collect();
            // Garder les petits albums fractionnés et borner le temps de calcul avant
            // que le planificateur puisse réévaluer les priorités.
            let block_budget = (pages.len().saturating_pow(2) / 16).clamp(1, 128);
            let time_budget = Duration::from_millis(150);
            let started = Instant::now();
            let mut blocks = 0;
            while left < pages.len() {
                let useful = pages[left].needs(&pages[right]) || pages[right].needs(&pages[left]);
                if useful {
                    collect_memory_block(&faces, &mut progress.faces, &separated, left, right);
                }
                blocks += usize::from(useful || block_budget == 1);
                right += 1;
                if right == pages.len() {
                    let start = left * PAGE_SIZE;
                    let end = (start + PAGE_SIZE).min(progress.faces.len());
                    for entry in &mut progress.faces[start..end] {
                        entry.update = NeighborUpdate::Complete;
                    }
                    left += 1;
                    right = left;
                }
                if blocks == block_budget || started.elapsed() >= time_budget {
                    break;
                }
            }

            let saved_signature = [checkpoint_prefix.as_slice(), signature.as_slice()].concat();
            let json =
                serde_json::to_string(&progress).map_err(|_| rusqlite::Error::InvalidQuery)?;
            db.execute(
                "INSERT OR REPLACE INTO unknown_group_progress
                (singleton,input_signature,left_page,right_page,neighbors)
                VALUES (1,?1,?2,?3,?4)",
                (&saved_signature, left, right, json),
            )?;
            if left < pages.len() {
                // Une ancienne publication ne peut plus être utilisée. La retirer
                // évite au planificateur de recalculer la signature à chaque lot.
                db.execute(
                    "DELETE FROM unknown_face_group_result WHERE singleton=1",
                    [],
                )?;
                return Ok(None);
            }
            let groups = finish_groups(progress.to_neighbors());
            let json = serde_json::to_string(&groups).map_err(|_| rusqlite::Error::InvalidQuery)?;
            db.execute(
                "INSERT OR REPLACE INTO unknown_face_group_result
                        (singleton,input_signature,groups_json) VALUES (1,?1,?2)",
                (&signature, json),
            )?;
            Ok(Some(groups))
        })
    }
}
