//! Normalisation des coordonnées GPS EXIF en degrés décimaux signés.
//! Une absence, un champ vide ou la paire (0, 0) ne produit jamais de position.

use std::fmt;

/// Angle brut : degrés décimaux ou degrés/minutes/secondes, toujours en valeur absolue.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Angle {
    Decimal(f64),
    Dms(f64, f64, f64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GpsError {
    /// Un seul axe est renseigné (valeur ou référence manquante).
    Incomplete,
    InvalidReference,
    NotFinite,
    OutOfRange,
}

impl fmt::Display for GpsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Incomplete => "Les coordonnées GPS sont incomplètes.",
                Self::InvalidReference => "La référence d’hémisphère GPS est invalide.",
                Self::NotFinite => "Une coordonnée GPS n’est pas un nombre fini.",
                Self::OutOfRange => "Une coordonnée GPS est hors bornes.",
            }
        )
    }
}

impl std::error::Error for GpsError {}

/// Retourne `Ok(None)` si les quatre champs sont absents (ou références vides) ou si le
/// résultat est exactement (0, 0), valeur typique d'un champ vide écrit par un appareil.
pub fn normalize_gps(
    latitude: Option<Angle>,
    latitude_ref: Option<&str>,
    longitude: Option<Angle>,
    longitude_ref: Option<&str>,
) -> Result<Option<(f64, f64)>, GpsError> {
    let (latitude_ref, longitude_ref) = (blank(latitude_ref), blank(longitude_ref));
    if latitude.is_none()
        && longitude.is_none()
        && latitude_ref.is_none()
        && longitude_ref.is_none()
    {
        return Ok(None);
    }
    let lat = axis(latitude, latitude_ref, "N", "S", 90.0)?;
    let lon = axis(longitude, longitude_ref, "E", "W", 180.0)?;
    Ok((lat != 0.0 || lon != 0.0).then_some((lat, lon)))
}

fn blank(reference: Option<&str>) -> Option<&str> {
    reference.map(str::trim).filter(|r| !r.is_empty())
}

fn axis(
    angle: Option<Angle>,
    reference: Option<&str>,
    plus: &str,
    minus: &str,
    max: f64,
) -> Result<f64, GpsError> {
    let (angle, reference) = angle.zip(reference).ok_or(GpsError::Incomplete)?;
    let negative = if reference.eq_ignore_ascii_case(minus) {
        true
    } else if reference.eq_ignore_ascii_case(plus) {
        false
    } else {
        return Err(GpsError::InvalidReference);
    };
    let magnitude = match angle {
        Angle::Decimal(d) => finite(d, d)?,
        Angle::Dms(d, m, s) => {
            let sum = d + m / 60.0 + s / 3600.0;
            finite(d, m)?;
            finite(s, sum)?;
            if m >= 60.0 || s >= 60.0 {
                return Err(GpsError::OutOfRange);
            }
            sum
        }
    };
    if !(0.0..=max).contains(&magnitude) {
        return Err(GpsError::OutOfRange);
    }
    Ok(if negative { -magnitude } else { magnitude })
}

/// Valide deux valeurs finies et positives ou nulles ; renvoie la seconde.
fn finite(a: f64, b: f64) -> Result<f64, GpsError> {
    if !a.is_finite() || !b.is_finite() {
        return Err(GpsError::NotFinite);
    }
    if a < 0.0 || b < 0.0 {
        return Err(GpsError::OutOfRange);
    }
    Ok(b)
}
