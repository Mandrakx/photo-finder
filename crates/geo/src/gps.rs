//! Normalisation des coordonnées GPS EXIF en degrés décimaux signés.
//! Les champs absents ou incomplets et la paire (0, 0) ne donnent aucune position.

use std::fmt;

/// Angle brut : degrés décimaux ou degrés/minutes/secondes, toujours en valeur absolue.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Angle {
    Decimal(f64),
    Dms(f64, f64, f64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GpsError {
    /// Une valeur ou une référence manque pour au moins un axe.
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
/// Une coordonnée nulle sur un seul axe est valide. Les champs présents mais incomplets
/// ou invalides donnent une erreur.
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
    let (degrees, minutes, seconds) = match angle {
        Angle::Decimal(degrees) => (degrees, 0.0, 0.0),
        Angle::Dms(degrees, minutes, seconds) => (degrees, minutes, seconds),
    };
    if !degrees.is_finite() || !minutes.is_finite() || !seconds.is_finite() {
        return Err(GpsError::NotFinite);
    }
    if !(0.0..=max).contains(&degrees)
        || !(0.0..60.0).contains(&minutes)
        || !(0.0..60.0).contains(&seconds)
    {
        return Err(GpsError::OutOfRange);
    }
    // Contrôler le reliquat avant la conversion, qui peut arrondir un excès à la borne.
    let remaining_seconds = minutes.mul_add(-60.0, (max - degrees) * 3600.0);
    if seconds > remaining_seconds {
        return Err(GpsError::OutOfRange);
    }
    let magnitude = degrees + (minutes * 60.0 + seconds) / 3600.0;
    Ok(if negative { -magnitude } else { magnitude })
}
