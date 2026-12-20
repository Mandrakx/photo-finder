//! Empreinte perceptuelle 64 bits (dHash) d’une image déjà décodée et orientée (ADR-0021).
//! Calcul en mémoire uniquement : rien n’est stocké dans la base dérivée à ce jalon.

use image::imageops::{resize, FilterType};
use image::DynamicImage;
use source_access::SourceRef;

use crate::decode::{decode_original, DecodeError};
use crate::PhotoFormat;

/// Distance de Hamming au plus égale à ce seuil : candidat proche doublon.
/// Provisoire : à mesurer sur un corpus autorisé (ADR-0021).
pub const CANDIDATE_MAX_DISTANCE: u32 = 10;

/// Résultat du calcul perceptuel pour un contenu.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PerceptualHash {
    /// Empreinte calculée, y compris si ses 64 bits valent zéro.
    Computed(u64),
    /// Décodage tenté sans obtenir de pixels.
    DecodeFailed(DecodeError),
    /// Calcul non tenté.
    Absent,
}

impl PerceptualHash {
    /// Ouvre la source en lecture seule et calcule le dHash des pixels orientés.
    pub fn from_original(source: &SourceRef, format: PhotoFormat) -> Self {
        let decoded = decode_original(source, format);
        Self::from_decode(Some(decoded.as_ref().map_err(|error| *error)))
    }

    /// Réutilise les pixels déjà orientés du décodeur. `None` signifie que
    /// le décodage n'a pas été tenté.
    pub fn from_decode(decoded: Option<Result<&DynamicImage, DecodeError>>) -> Self {
        match decoded {
            None => Self::Absent,
            Some(Err(error)) => Self::DecodeFailed(error),
            Some(Ok(image)) => Self::Computed(dhash(image)),
        }
    }
}

/// dHash : niveaux de gris réduits à 9x8, un bit par comparaison horizontale.
/// Les pixels doivent déjà être orientés pour l’affichage.
pub fn dhash(image: &DynamicImage) -> u64 {
    let small = resize(&image.to_luma8(), 9, 8, FilterType::Triangle);
    let mut hash = 0u64;
    for y in 0..8 {
        for x in 0..8 {
            hash = (hash << 1) | u64::from(small.get_pixel(x, y)[0] < small.get_pixel(x + 1, y)[0]);
        }
    }
    hash
}

pub fn hamming_distance(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}
