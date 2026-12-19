use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap};
use std::num::NonZeroUsize;

/// Identité commune aux vecteurs image et texte d'un même espace cosinus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VectorGeneration {
    pub model_id: String,
    pub model_version: String,
    /// Version du contrat d'encodage (normalisation, prétraitement image et tokenizer).
    pub preprocessing_version: String,
    pub dimension: NonZeroUsize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VectorError {
    IncompatibleGeneration,
    WrongDimension { expected: usize, actual: usize },
    InvalidUnitVector,
}

/// Un résultat du balayage exact, classé par score décroissant puis identifiant croissant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SemanticHit<'a> {
    pub photo_id: &'a str,
    pub score: f32,
}

/// Matrice FP32 contiguë en mémoire, reconstruite à partir du catalogue.
/// Une ligne par fiche, avec la même génération pour toutes les lignes.
pub struct ExactImageMatrix {
    generation: VectorGeneration,
    vectors: Vec<f32>,
    photo_ids: Vec<String>,
    rows: HashMap<String, usize>,
}

impl ExactImageMatrix {
    pub fn new(generation: VectorGeneration) -> Self {
        Self {
            generation,
            vectors: Vec::new(),
            photo_ids: Vec::new(),
            rows: HashMap::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.photo_ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.photo_ids.is_empty()
    }

    /// Ajoute ou remplace la ligne de la révision courante, après validation
    /// du catalogue. Le consommateur résout les révisions et les copies en amont.
    /// Pour reconstruire, alimenter une matrice neuve par lots de lignes courantes.
    /// Un refus laisse la matrice intacte et permet de signaler la fiche à réindexer.
    pub fn upsert(
        &mut self,
        photo_id: &str,
        generation: &VectorGeneration,
        vector: &[f32],
    ) -> Result<(), VectorError> {
        self.validate(generation, vector)?;
        let dimension = self.generation.dimension.get();
        if let Some(&row) = self.rows.get(photo_id) {
            self.vectors[row * dimension..(row + 1) * dimension].copy_from_slice(vector);
        } else {
            self.rows.insert(photo_id.to_owned(), self.len());
            self.photo_ids.push(photo_id.to_owned());
            self.vectors.extend_from_slice(vector);
        }
        Ok(())
    }

    /// Retire la fiche, notamment si sa révision active n'a plus de vecteur compatible.
    pub fn remove(&mut self, photo_id: &str) -> bool {
        let Some(row) = self.rows.remove(photo_id) else {
            return false;
        };
        let dimension = self.generation.dimension.get();
        self.photo_ids.swap_remove(row);
        if let Some(moved_id) = self.photo_ids.get(row) {
            let last = self.photo_ids.len() * dimension;
            self.vectors
                .copy_within(last..last + dimension, row * dimension);
            *self
                .rows
                .get_mut(moved_id)
                .expect("ligne de la fiche déplacée") = row;
        }
        self.vectors.truncate(self.photo_ids.len() * dimension);
        true
    }

    /// Balaye toutes les lignes admissibles et conserve au plus `limit` résultats.
    /// Le prédicat s'applique avant le classement (filtres, exclusion de la fiche exemple).
    pub fn search(
        &self,
        generation: &VectorGeneration,
        query: &[f32],
        limit: usize,
        mut eligible: impl FnMut(&str) -> bool,
    ) -> Result<Vec<SemanticHit<'_>>, VectorError> {
        self.validate(generation, query)?;
        let mut best = BinaryHeap::new();
        if limit == 0 {
            return Ok(Vec::new());
        }
        for (photo_id, vector) in self
            .photo_ids
            .iter()
            .zip(self.vectors.chunks_exact(self.generation.dimension.get()))
        {
            if !eligible(photo_id) {
                continue;
            }
            let score = vector
                .iter()
                .zip(query)
                .map(|(value, weight)| value * weight)
                .sum();
            let hit = Reverse(RankedHit(SemanticHit { photo_id, score }));
            if best.len() < limit {
                best.push(hit);
            } else if let Some(mut worst) = best.peek_mut() {
                if hit < *worst {
                    *worst = hit;
                }
            }
        }
        Ok(best
            .into_sorted_vec()
            .into_iter()
            .map(|Reverse(hit)| hit.0)
            .collect())
    }

    fn validate(&self, generation: &VectorGeneration, vector: &[f32]) -> Result<(), VectorError> {
        if &self.generation != generation {
            return Err(VectorError::IncompatibleGeneration);
        }
        let expected = self.generation.dimension.get();
        if vector.len() != expected {
            return Err(VectorError::WrongDimension {
                expected,
                actual: vector.len(),
            });
        }
        let norm = vector
            .iter()
            .map(|&value| f64::from(value).powi(2))
            .sum::<f64>()
            .sqrt();
        if !norm.is_finite() || (norm - 1.0).abs() > 1e-3 {
            return Err(VectorError::InvalidUnitVector);
        }
        Ok(())
    }
}

struct RankedHit<'a>(SemanticHit<'a>);

impl Ord for RankedHit<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        // Les scores sont finis. Une égalité numérique inclut les zéros signés.
        self.0
            .score
            .partial_cmp(&other.0.score)
            .expect("score fini")
            .then_with(|| other.0.photo_id.cmp(self.0.photo_id))
    }
}

impl PartialOrd for RankedHit<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for RankedHit<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for RankedHit<'_> {}
