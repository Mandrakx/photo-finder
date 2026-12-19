use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};

use rusqlite::{functions::FunctionFlags, Connection, OptionalExtension, Result};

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
            let has_faces: bool = db.query_row(
                "SELECT EXISTS(SELECT 1 FROM visible_face_regions r WHERE NOT EXISTS
             (SELECT 1 FROM confirmed_face_people c WHERE c.face_id=r.face_id))",
                [],
                |row| row.get(0),
            )?;
            if !has_faces {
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
                Some(signature) => {
                    // Un point de reprise distinct indique une passe à terminer.
                    // La publication vérifiera ses entrées même si le catalogue évolue.
                    let running: bool = db.query_row(
                        "SELECT EXISTS(SELECT 1 FROM unknown_group_progress
                         WHERE singleton=1 AND input_signature<>?1)",
                        [&signature],
                        |row| row.get(0),
                    )?;
                    Ok(running || grouping_inputs(db, false)?.signature != signature)
                }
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
            Ok(finish_groups(&neighbors))
        })
    }
}

// Tous les scores retenus sont positifs. Les bits IEEE préservent leur ordre
// et leur valeur exacte lors du passage dans le point de reprise JSON.
type Neighbors = BTreeMap<String, Vec<(String, u64)>>;

const PAGE_SIZE: usize = 128;
const CHECKPOINT_INTERVAL: usize = 64;
const NEIGHBOR_LIMIT: usize = 8;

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
            list.truncate(NEIGHBOR_LIMIT);
        }
    }
    Ok(())
}

fn finish_groups(neighbors: &Neighbors) -> Vec<Vec<String>> {
    // Une paire doit figurer dans les deux voisinages. Commencer par les plus proches.
    let mutual = |a: &str, b: &str| neighbors[b].iter().any(|(id, _)| id == a);
    let mut edges = Vec::new();
    for (face, list) in neighbors {
        for (other, score) in list {
            if face < other && mutual(face, other) {
                edges.push((*score, face.as_str(), other.as_str()));
            }
        }
    }
    edges.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| (a.1, a.2).cmp(&(b.1, b.2))));
    let mut groups: Vec<Vec<&str>> = neighbors.keys().map(|id| vec![id.as_str()]).collect();
    let mut membership: HashMap<_, _> = neighbors
        .keys()
        .enumerate()
        .map(|(index, id)| (id.as_str(), index))
        .collect();
    for (_, left, right) in edges {
        let (a, b) = (membership[left], membership[right]);
        if a != b
            && groups[a]
                .iter()
                .all(|x| groups[b].iter().all(|y| mutual(x, y) && mutual(y, x)))
        {
            let (keep, merge) = (a.min(b), a.max(b));
            let members = std::mem::take(&mut groups[merge]);
            for &id in &members {
                membership.insert(id, keep);
            }
            groups[keep].extend(members);
        }
    }
    groups
        .into_iter()
        .filter(|group| !group.is_empty())
        .map(|mut group| {
            group.sort_unstable();
            group.into_iter().map(str::to_owned).collect()
        })
        .collect()
}

struct GroupingInputs {
    signature: Vec<u8>,
    has_faces: bool,
    faces: Vec<GroupingFace>,
    separations: HashSet<(String, String)>,
}

struct GroupingFace {
    id: String,
    photo_id: String,
    embedding: Option<GroupingEmbedding>,
}

#[derive(PartialEq)]
struct GroupingEmbedding {
    values: [f64; 128],
    norm_squared: f64,
}

impl GroupingEmbedding {
    fn decode(bytes: &[u8]) -> Self {
        let (chunks, _) = bytes.as_chunks::<4>();
        let values = std::array::from_fn(|i| f64::from(f32::from_le_bytes(chunks[i])));
        let norm_squared = values.iter().map(|value| value * value).sum();
        Self {
            values,
            norm_squared,
        }
    }

    fn cosine(&self, other: &Self) -> f64 {
        // Même ordre de sommation que sface_cosine, y compris au seuil et à égalité.
        let dot = self
            .values
            .iter()
            .zip(other.values.iter())
            .map(|(a, b)| a * b)
            .sum::<f64>();
        dot / (self.norm_squared * other.norm_squared).sqrt()
    }
}

// Lie la progression aux entrées effectivement utilisées par le calcul. Une
// correction intervenue pendant la fermeture doit invalider le voisinage.
fn grouping_inputs(db: &Connection, load_faces: bool) -> Result<GroupingInputs> {
    use sha2::{Digest, Sha256};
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
    let mut faces = Vec::new();
    let mut has_faces = false;
    while let Some(row) = rows.next()? {
        has_faces = true;
        let id = row.get_ref(0)?.as_str()?;
        let photo_id = row.get_ref(1)?.as_str()?;
        let vector = row.get_ref(2)?.as_blob_or_null()?;
        field(id.as_bytes());
        field(photo_id.as_bytes());
        field(vector.unwrap_or_default());
        if load_faces {
            faces.push(GroupingFace {
                id: id.into(),
                photo_id: photo_id.into(),
                embedding: vector.map(GroupingEmbedding::decode),
            });
        }
    }
    field(b"");
    let mut pairs = db.prepare(
        "SELECT first_face_id,second_face_id FROM face_separations
                                ORDER BY first_face_id,second_face_id",
    )?;
    let mut rows = pairs.query([])?;
    let mut separations = HashSet::new();
    while let Some(row) = rows.next()? {
        let first = row.get_ref(0)?.as_str()?;
        let second = row.get_ref(1)?.as_str()?;
        field(first.as_bytes());
        field(second.as_bytes());
        if load_faces {
            separations.insert((first.into(), second.into()));
        }
    }
    Ok(GroupingInputs {
        signature: hash.finalize().to_vec(),
        has_faces,
        faces,
        separations,
    })
}

fn current_published_groups(db: &Connection) -> Result<Option<Vec<Vec<String>>>> {
    let inputs = grouping_inputs(db, false)?;
    if !inputs.has_faces {
        return Ok(Some(Vec::new()));
    }
    published_groups(db, &inputs.signature)
}

fn published_groups(db: &Connection, signature: &[u8]) -> Result<Option<Vec<Vec<String>>>> {
    let json: Option<String> = db.query_row(
        "SELECT groups_json FROM unknown_face_group_result WHERE singleton=1 AND input_signature=?1",
        [signature], |r| r.get(0)).optional()?;
    json.map(|s| serde_json::from_str(&s).map_err(|_| rusqlite::Error::InvalidQuery))
        .transpose()
}

type PagePair = (usize, usize);
type RankedNeighbors = Vec<(usize, u64)>;

#[derive(PartialEq, Eq)]
struct GroupingCheckpoint {
    signature: Vec<u8>,
    cursor: PagePair,
}

struct GroupingPass {
    inputs: GroupingInputs,
    neighbors: Vec<RankedNeighbors>,
    exclusions: HashSet<(usize, usize)>,
    // Une ligne sale doit reconstruire son classement. Les autres peuvent garder
    // leurs huit meilleurs voisins et comparer les paires touchant une ligne sale.
    dirty_faces: Vec<bool>,
    dirty_pages: Vec<bool>,
    cursor: PagePair,
    checkpoint: Option<GroupingCheckpoint>,
    blocks_since_checkpoint: usize,
}

impl GroupingPass {
    fn new(inputs: GroupingInputs, previous: Option<&Self>) -> Self {
        let indices: HashMap<_, _> = inputs
            .faces
            .iter()
            .enumerate()
            .map(|(index, face)| (face.id.as_str(), index))
            .collect();
        let exclusions = inputs
            .separations
            .iter()
            .filter_map(|(a, b)| Some((*indices.get(a.as_str())?, *indices.get(b.as_str())?)))
            .collect();
        let mut neighbors = vec![Vec::new(); inputs.faces.len()];
        let mut dirty_faces = vec![true; inputs.faces.len()];
        if let Some(previous) = previous.filter(|pass| pass.complete()) {
            let unchanged: Vec<_> = previous
                .inputs
                .faces
                .iter()
                .map(|old| {
                    let &index = indices.get(old.id.as_str())?;
                    let new = &inputs.faces[index];
                    (old.photo_id == new.photo_id && old.embedding == new.embedding)
                        .then_some(index)
                })
                .collect();
            for (old, index) in unchanged.iter().enumerate() {
                let Some(index) = *index else { continue };
                // Si un voisin retenu change, un candidat écarté peut remonter
                // dans le classement. Il faut alors reconstruire la ligne.
                if let Some(list) = previous.neighbors[old]
                    .iter()
                    .map(|&(other, score)| Some((unchanged[other]?, score)))
                    .collect::<Option<RankedNeighbors>>()
                {
                    dirty_faces[index] = false;
                    neighbors[index] = list;
                }
            }
            for (a, b) in inputs
                .separations
                .symmetric_difference(&previous.inputs.separations)
            {
                if let (Some(&a), Some(&b)) = (indices.get(a.as_str()), indices.get(b.as_str())) {
                    dirty_faces[a] = true;
                    dirty_faces[b] = true;
                    neighbors[a].clear();
                    neighbors[b].clear();
                }
            }
        }
        let dirty_pages = dirty_faces
            .chunks(PAGE_SIZE)
            .map(|page| page.contains(&true))
            .collect();
        let mut pass = Self {
            inputs,
            neighbors,
            exclusions,
            dirty_faces,
            dirty_pages,
            cursor: (0, 0),
            checkpoint: None,
            blocks_since_checkpoint: 0,
        };
        pass.skip_clean_pages();
        pass
    }

    fn complete(&self) -> bool {
        self.cursor.0 == self.dirty_pages.len()
    }

    fn next_pair(&mut self) {
        self.cursor.1 += 1;
        if self.cursor.1 == self.dirty_pages.len() {
            self.cursor = (self.cursor.0 + 1, self.cursor.0 + 1);
        }
    }

    fn skip_clean_pages(&mut self) {
        while !self.complete()
            && !self.dirty_pages[self.cursor.0]
            && !self.dirty_pages[self.cursor.1]
        {
            self.next_pair();
        }
    }

    fn advance(&mut self) {
        if self.complete() {
            return;
        }
        let (left, right) = self.cursor;
        let faces = &self.inputs.faces;
        let start = right * PAGE_SIZE;
        let end = (start + PAGE_SIZE).min(faces.len());
        for a in left * PAGE_SIZE..((left + 1) * PAGE_SIZE).min(faces.len()) {
            let Some(left_embedding) = &faces[a].embedding else {
                continue;
            };
            for b in start.max(a + 1)..end {
                if !(self.dirty_faces[a] || self.dirty_faces[b])
                    || faces[a].photo_id == faces[b].photo_id
                {
                    continue;
                }
                let Some(right_embedding) = &faces[b].embedding else {
                    continue;
                };
                if self.exclusions.contains(&(a, b)) {
                    continue;
                }
                let score = left_embedding.cosine(right_embedding);
                if score >= THRESHOLD {
                    rank_neighbor(&mut self.neighbors[a], b, score.to_bits());
                    rank_neighbor(&mut self.neighbors[b], a, score.to_bits());
                }
            }
        }
        self.blocks_since_checkpoint += 1;
        self.next_pair();
        self.skip_clean_pages();
    }

    fn neighbors_by_id(&self) -> Neighbors {
        self.inputs
            .faces
            .iter()
            .zip(&self.neighbors)
            .map(|(face, list)| {
                let list = list
                    .iter()
                    .map(|&(index, score)| (self.inputs.faces[index].id.clone(), score))
                    .collect();
                (face.id.clone(), list)
            })
            .collect()
    }

    fn restore(&mut self, checkpoint: GroupingCheckpoint, json: &str) -> Result<()> {
        // Le schéma et le JSON sont ceux des anciens points de reprise.
        let neighbors: Neighbors =
            serde_json::from_str(json).map_err(|_| rusqlite::Error::InvalidQuery)?;
        let indices: HashMap<_, _> = self
            .inputs
            .faces
            .iter()
            .enumerate()
            .map(|(index, face)| (face.id.as_str(), index))
            .collect();
        for (face, list) in &neighbors {
            let index = *indices
                .get(face.as_str())
                .ok_or(rusqlite::Error::InvalidQuery)?;
            self.neighbors[index] = list
                .iter()
                .map(|(id, score)| {
                    Ok((
                        *indices
                            .get(id.as_str())
                            .ok_or(rusqlite::Error::InvalidQuery)?,
                        *score,
                    ))
                })
                .collect::<Result<_>>()?;
        }
        self.cursor = checkpoint.cursor;
        self.checkpoint = Some(checkpoint);
        Ok(())
    }

    fn save(&mut self, db: &Connection) -> Result<()> {
        let json = serde_json::to_string(&self.neighbors_by_id())
            .map_err(|_| rusqlite::Error::InvalidQuery)?;
        let (left, right) = self.cursor;
        db.execute(
            "INSERT OR REPLACE INTO unknown_group_progress
                (singleton,input_signature,left_page,right_page,neighbors)
             VALUES (1,?1,?2,?3,?4)",
            (&self.inputs.signature, left, right, json),
        )?;
        self.checkpoint = Some(GroupingCheckpoint {
            signature: self.inputs.signature.clone(),
            cursor: self.cursor,
        });
        self.blocks_since_checkpoint = 0;
        Ok(())
    }
}

fn rank_neighbor(list: &mut RankedNeighbors, other: usize, score: u64) {
    let candidate = (other, score);
    let rank = list.partition_point(|entry| {
        (entry.1, std::cmp::Reverse(entry.0)) > (score, std::cmp::Reverse(other))
    });
    if rank < NEIGHBOR_LIMIT && list.get(rank) != Some(&candidate) {
        if list.len() == NEIGHBOR_LIMIT {
            list.pop();
        }
        list.insert(rank, candidate);
    }
}

fn grouping_checkpoint(db: &Connection) -> Result<Option<GroupingCheckpoint>> {
    db.query_row(
        "SELECT input_signature,left_page,right_page FROM unknown_group_progress WHERE singleton=1",
        [],
        |row| {
            Ok(GroupingCheckpoint {
                signature: row.get(0)?,
                cursor: (row.get(1)?, row.get(2)?),
            })
        },
    )
    .optional()
}

thread_local! {
    // Le répartiteur ouvre un rédacteur par bloc, sur le même thread. L'état
    // réutilisable reste borné à un catalogue par thread et ne possède aucun fichier.
    static GROUPING_PASS: RefCell<Option<(String, GroupingPass)>> = const { RefCell::new(None) };
}

impl CatalogWriter {
    /// Traite au plus un couple de pages, avec un point de reprise périodique.
    /// Some contient le résultat complet de la génération courante.
    pub fn advance_unknown_face_groups(&mut self) -> Result<Option<Vec<Vec<String>>>> {
        let (result, cache) = self.write(|db| {
            let path = db.path().filter(|path| !path.is_empty());
            let saved = grouping_checkpoint(db)?;
            let cached = GROUPING_PASS.take().and_then(|(key, pass)| {
                (path == Some(key.as_str()) && pass.checkpoint == saved).then_some(pass)
            });
            let running = cached.as_ref().is_some_and(|pass| !pass.complete());
            let mut pass = if running {
                cached.unwrap()
            } else {
                let inputs = grouping_inputs(db, true)?;
                if let Some(groups) = published_groups(db, &inputs.signature)? {
                    // Un retour aux entrées publiées peut laisser un ancien calcul en attente.
                    if saved
                        .as_ref()
                        .is_some_and(|saved| saved.signature != inputs.signature)
                    {
                        db.execute("DELETE FROM unknown_group_progress WHERE singleton=1", [])?;
                    }
                    return Ok((
                        Some(groups),
                        path.zip(cached).map(|(p, pass)| (p.to_owned(), pass)),
                    ));
                }
                let mut pass = GroupingPass::new(inputs, cached.as_ref());
                if let Some(saved) = saved.filter(|saved| saved.signature == pass.inputs.signature)
                {
                    let json: String = db.query_row(
                        "SELECT neighbors FROM unknown_group_progress WHERE singleton=1",
                        [],
                        |row| row.get(0),
                    )?;
                    pass.restore(saved, &json)?;
                }
                pass
            };

            pass.advance();
            if pass.complete() {
                // Une confirmation, une séparation ou un import peut être intervenu
                // entre deux admissions. Réutiliser le classement terminé pour
                // recalculer les lignes touchées et les nouvelles paires.
                if running && grouping_inputs(db, false)?.signature != pass.inputs.signature {
                    pass = GroupingPass::new(grouping_inputs(db, true)?, Some(&pass));
                }
                if pass.complete() {
                    let groups = finish_groups(&pass.neighbors_by_id());
                    let json = serde_json::to_string(&groups)
                        .map_err(|_| rusqlite::Error::InvalidQuery)?;
                    pass.save(db)?;
                    db.execute(
                        "INSERT OR REPLACE INTO unknown_face_group_result
                            (singleton,input_signature,groups_json) VALUES (1,?1,?2)",
                        (&pass.inputs.signature, json),
                    )?;
                    return Ok((Some(groups), path.map(|path| (path.to_owned(), pass))));
                }
            }
            if pass.checkpoint.is_none() || pass.blocks_since_checkpoint >= CHECKPOINT_INTERVAL {
                pass.save(db)?;
            }
            Ok((None, path.map(|path| (path.to_owned(), pass))))
        })?;
        // Rendre le cache visible après validation de la transaction.
        GROUPING_PASS.replace(cache);
        Ok(result)
    }
}
