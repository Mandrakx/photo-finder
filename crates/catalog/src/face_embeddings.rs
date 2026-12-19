use std::collections::{HashMap, HashSet};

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
                Some(signature) => Ok(grouping_inputs(db, None)?.1 != signature),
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
type Neighbors = std::collections::BTreeMap<String, Vec<(String, u64)>>;

fn group_pages(ids: &[String]) -> Result<Vec<String>> {
    ids.chunks(128)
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
            list.truncate(8);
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
                edges.push((*score, face, other));
            }
        }
    }
    edges.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| (a.1, a.2).cmp(&(b.1, b.2))));
    let mut groups: Vec<Vec<String>> = neighbors.keys().map(|id| vec![id.clone()]).collect();
    let mut membership: HashMap<_, _> = neighbors
        .keys()
        .enumerate()
        .map(|(index, id)| (id.as_str(), index))
        .collect();
    for (_, left, right) in edges {
        let (a, b) = (membership[left.as_str()], membership[right.as_str()]);
        if a != b
            && groups[a]
                .iter()
                .all(|x| groups[b].iter().all(|y| mutual(x, y) && mutual(y, x)))
        {
            let target = a.min(b);
            let members = std::mem::take(&mut groups[a.max(b)]);
            for id in &members {
                *membership.get_mut(id.as_str()).unwrap() = target;
            }
            groups[target].extend(members);
        }
    }
    groups.retain(|group| !group.is_empty());
    for group in &mut groups {
        group.sort();
    }
    groups
}

// Lie la progression aux entrées effectivement utilisées par le calcul. Une
// correction intervenue pendant la fermeture doit invalider le voisinage.
fn grouping_inputs(
    db: &Connection,
    mut inputs: Option<&mut GroupingInputs>,
) -> Result<(Vec<String>, Vec<u8>)> {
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
    let mut ids = Vec::new();
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        field(id.as_bytes());
        let photo = row.get_ref(1)?.as_str()?;
        let vector = row.get_ref(2)?.as_blob_or_null()?;
        field(photo.as_bytes());
        field(vector.unwrap_or_default());
        if let Some(inputs) = inputs.as_deref_mut() {
            inputs
                .faces
                .push((photo.to_owned(), vector.map(GroupingVector::decode)));
        }
        ids.push(id);
    }
    field(b"");
    let mut pairs = db.prepare(
        "SELECT first_face_id,second_face_id FROM face_separations
                                ORDER BY first_face_id,second_face_id",
    )?;
    let mut rows = pairs.query([])?;
    while let Some(row) = rows.next()? {
        let left = row.get_ref(0)?.as_str()?;
        let right = row.get_ref(1)?.as_str()?;
        field(left.as_bytes());
        field(right.as_bytes());
        if let Some(inputs) = inputs.as_deref_mut() {
            let index = |id: &str| ids.binary_search_by(|face| face.as_str().cmp(id));
            if let (Ok(a), Ok(b)) = (index(left), index(right)) {
                inputs.separations.insert((a, b));
            }
        }
    }
    Ok((ids, hash.finalize().to_vec()))
}

fn current_published_groups(db: &Connection) -> Result<Option<Vec<Vec<String>>>> {
    let (ids, signature) = grouping_inputs(db, None)?;
    if ids.is_empty() {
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

const GROUP_PAGE_SIZE: usize = 128;
const GROUP_CHECKPOINT_INTERVAL: usize = 256;

struct GroupingVector {
    values: [f64; 128],
    norm_squared: f64,
}

impl GroupingVector {
    fn decode(bytes: &[u8]) -> Self {
        // Le schéma SFace impose 128 composantes f32.
        let mut values = [0.0; 128];
        for (value, bytes) in values.iter_mut().zip(bytes.as_chunks::<4>().0) {
            *value = f64::from(f32::from_le_bytes(*bytes));
        }
        let norm_squared = values.iter().map(|value| value * value).sum();
        Self {
            values,
            norm_squared,
        }
    }

    fn cosine(&self, other: &Self) -> f64 {
        // Même ordre d'accumulation et même dénominateur que sface_cosine.
        let dot: f64 = self
            .values
            .iter()
            .zip(&other.values)
            .map(|(a, b)| a * b)
            .sum();
        dot / (self.norm_squared * other.norm_squared).sqrt()
    }
}

#[derive(Default)]
struct GroupingInputs {
    faces: Vec<(String, Option<GroupingVector>)>,
    separations: HashSet<(usize, usize)>,
}

/// Instantané d'une passe, conservé par l'ordonnanceur entre les admissions.
pub struct UnknownFaceGrouping {
    ids: Vec<String>,
    inputs: GroupingInputs,
    signature: Vec<u8>,
    left: usize,
    right: usize,
    blocks_since_load: usize,
    neighbors: Neighbors,
}

impl CatalogReader {
    /// Charge les vecteurs et, si compatible, le dernier point de reprise.
    pub fn start_unknown_face_grouping(&mut self) -> Result<Option<UnknownFaceGrouping>> {
        self.snapshot(|db| {
            let mut inputs = GroupingInputs::default();
            let (ids, signature) = grouping_inputs(db, Some(&mut inputs))?;
            if ids.is_empty() || published_groups(db, &signature)?.is_some() {
                return Ok(None);
            }
            let saved = db
                .query_row(
                    "SELECT left_page,right_page,neighbors FROM unknown_group_progress
                 WHERE singleton=1 AND input_signature=?1",
                    [&signature],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2)?)),
                )
                .optional()?;
            let (left, right, neighbors) = match saved {
                Some((left, right, json)) => (
                    left,
                    right,
                    serde_json::from_str(&json).map_err(|_| rusqlite::Error::InvalidQuery)?,
                ),
                None => (0, 0, Neighbors::new()),
            };
            Ok(Some(UnknownFaceGrouping {
                ids,
                inputs,
                signature,
                left,
                right,
                blocks_since_load: 0,
                neighbors,
            }))
        })
    }
}

impl UnknownFaceGrouping {
    fn pages(&self) -> usize {
        self.ids.len().div_ceil(GROUP_PAGE_SIZE)
    }

    pub fn is_complete(&self) -> bool {
        self.left == self.pages()
    }

    /// Calcule un bloc en mémoire et indique si le curseur doit être persisté.
    pub fn advance(&mut self) -> bool {
        if self.is_complete() {
            return true;
        }
        let page = |index: usize| {
            let start = index * GROUP_PAGE_SIZE;
            start..(start + GROUP_PAGE_SIZE).min(self.ids.len())
        };
        for index in page(self.left).chain(page(self.right)) {
            if !self.neighbors.contains_key(&self.ids[index]) {
                self.neighbors.insert(self.ids[index].clone(), Vec::new());
            }
        }
        for a in page(self.left) {
            let (photo_a, Some(vector_a)) = &self.inputs.faces[a] else {
                continue;
            };
            for b in page(self.right).filter(|b| a < *b) {
                let (photo_b, Some(vector_b)) = &self.inputs.faces[b] else {
                    continue;
                };
                if photo_a == photo_b {
                    continue;
                }
                let score = vector_a.cosine(vector_b);
                if score >= THRESHOLD && !self.inputs.separations.contains(&(a, b)) {
                    Self::keep_neighbor(&self.ids, &mut self.neighbors, a, b, score.to_bits());
                    Self::keep_neighbor(&self.ids, &mut self.neighbors, b, a, score.to_bits());
                }
            }
        }
        self.right += 1;
        if self.right == self.pages() {
            self.left += 1;
            self.right = self.left;
        }
        self.blocks_since_load += 1;
        self.is_complete()
            || self.blocks_since_load == 1
            || self
                .blocks_since_load
                .is_multiple_of(GROUP_CHECKPOINT_INTERVAL)
    }

    fn keep_neighbor(ids: &[String], neighbors: &mut Neighbors, a: usize, b: usize, score: u64) {
        let other = &ids[b];
        let list = neighbors.get_mut(&ids[a]).unwrap();
        let rank =
            list.partition_point(|(id, prior)| *prior > score || (*prior == score && id < other));
        if rank < 8 {
            if list.len() == 8 {
                list.pop();
            }
            list.insert(rank, (other.clone(), score));
        }
    }
}

impl CatalogWriter {
    /// Le résultat et son curseur final sont atomiques. Une correction qui
    /// intervient pendant la passe rend cet instantané inéligible à la publication.
    pub fn checkpoint_unknown_face_grouping(
        &mut self,
        pass: &UnknownFaceGrouping,
    ) -> Result<Option<Vec<Vec<String>>>> {
        self.write(|db| {
            let groups = if pass.is_complete() {
                if grouping_inputs(db, None)?.1 != pass.signature {
                    return Ok(None);
                }
                Some(finish_groups(&pass.neighbors))
            } else {
                None
            };
            let json = serde_json::to_string(&pass.neighbors)
                .map_err(|_| rusqlite::Error::InvalidQuery)?;
            db.execute(
                "INSERT OR REPLACE INTO unknown_group_progress
                (singleton,input_signature,left_page,right_page,neighbors)
                VALUES (1,?1,?2,?3,?4)",
                (&pass.signature, pass.left, pass.right, json),
            )?;
            if let Some(groups) = &groups {
                let json =
                    serde_json::to_string(groups).map_err(|_| rusqlite::Error::InvalidQuery)?;
                db.execute(
                    "INSERT OR REPLACE INTO unknown_face_group_result
                        (singleton,input_signature,groups_json) VALUES (1,?1,?2)",
                    (&pass.signature, json),
                )?;
            }
            Ok(groups)
        })
    }
}
