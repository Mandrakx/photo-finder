//! Normalisation d'une réponse ExifTool `-j -G1 -n` pour une seule image.
//! Les valeurs décrivent la révision lue, indépendamment des corrections utilisateur.

use chrono::{NaiveDate, NaiveTime};
use photo_finder_geo::gps::{normalize_gps, Angle};
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::fmt;

type Tags = Map<String, Value>;

#[derive(Debug, PartialEq, serde::Serialize)]
pub struct ExtractedMetadata {
    pub date: Option<PhotoDate>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub lens: Option<String>,
    pub aperture_f_number: Option<f64>,
    pub exposure_seconds: Option<f64>,
    pub iso: Option<u32>,
    pub orientation: Option<u8>,
    pub gps: Option<GpsMetadata>,
    pub keywords: Vec<String>,
}

#[derive(Debug, PartialEq, serde::Serialize)]
pub struct PhotoDate {
    /// Date ISO locale, éventuellement suivie de l'heure et des fractions de seconde.
    pub local: String,
    /// Décalage normalisé ±HH:MM uniquement si disponible.
    pub offset: Option<String>,
    pub source: DateSource,
}

#[derive(Debug, PartialEq, serde::Serialize)]
pub enum DateSource {
    CaptureTag(&'static str),
    OriginalFileModified,
}

#[derive(Debug, PartialEq, serde::Serialize)]
pub struct GpsMetadata {
    /// Groupe ExifTool d'origine des deux axes. Les groupes ne sont jamais mélangés.
    pub group: &'static str,
    pub raw_latitude: Option<Value>,
    pub raw_longitude: Option<Value>,
    pub raw_latitude_ref: Option<Value>,
    pub raw_longitude_ref: Option<Value>,
    /// None signale des balises présentes mais incomplètes ou invalides.
    pub decimal_degrees: Option<(f64, f64)>,
}

#[derive(Debug, PartialEq)]
pub enum MetadataError {
    InvalidJson,
    ExpectedSingleRecord,
    ToolError,
}

impl fmt::Display for MetadataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidJson => "Sortie JSON des métadonnées illisible.",
            Self::ExpectedSingleRecord => "Une seule fiche de métadonnées est attendue.",
            Self::ToolError => "ExifTool a signalé un échec de lecture.",
        })
    }
}

impl std::error::Error for MetadataError {}

/// `original_modified_at` provient du fichier original ouvert en lecture. Les dates
/// System renvoyées pour une copie de travail ou pour stdin sont ignorées.
pub fn normalize_exiftool(
    json: &[u8],
    original_modified_at: Option<&str>,
) -> Result<ExtractedMetadata, MetadataError> {
    let output: Value = serde_json::from_slice(json).map_err(|_| MetadataError::InvalidJson)?;
    let tags = match output.as_array().map(Vec::as_slice) {
        Some([record]) => record.as_object(),
        _ => None,
    }
    .ok_or(MetadataError::ExpectedSingleRecord)?;
    if tags.contains_key("ExifTool:Error") || tags.contains_key("Error") {
        return Err(MetadataError::ToolError);
    }
    Ok(ExtractedMetadata {
        date: capture_date(tags).or_else(|| {
            parse_date(
                original_modified_at?,
                None,
                DateSource::OriginalFileModified,
            )
        }),
        make: first(tags, &["IFD0:Make", "XMP-tiff:Make"], text),
        model: first(tags, &["IFD0:Model", "XMP-tiff:Model"], text),
        lens: first(
            tags,
            &["ExifIFD:LensModel", "XMP-exifEX:LensModel", "XMP-aux:Lens"],
            text,
        ),
        aperture_f_number: first(tags, &["ExifIFD:FNumber", "XMP-exif:FNumber"], positive),
        exposure_seconds: first(
            tags,
            &["ExifIFD:ExposureTime", "XMP-exif:ExposureTime"],
            positive,
        ),
        iso: first(
            tags,
            &[
                "ExifIFD:ISO",
                "ExifIFD:PhotographicSensitivity",
                "XMP-exif:ISOSpeedRatings",
            ],
            |v| {
                let v = v.as_array().and_then(|a| a.first()).unwrap_or(v);
                unsigned(v).filter(|n| *n > 0)
            },
        ),
        orientation: first(tags, &["IFD0:Orientation", "XMP-tiff:Orientation"], |v| {
            unsigned(v).filter(|n| (1..=8).contains(n)).map(|n| n as u8)
        }),
        gps: gps(tags),
        keywords: keywords(tags),
    })
}

fn first<T>(tags: &Tags, names: &[&str], parse: impl Fn(&Value) -> Option<T>) -> Option<T> {
    names
        .iter()
        .find_map(|name| tags.get(*name).and_then(&parse))
}

fn clean(s: &str) -> Option<&str> {
    let s = s.trim();
    (!s.is_empty() && !s.contains(char::REPLACEMENT_CHARACTER) && !s.chars().any(char::is_control))
        .then_some(s)
}

fn text(v: &Value) -> Option<String> {
    clean(v.as_str()?).map(str::to_owned)
}

fn number(v: &Value) -> Option<f64> {
    let n = v.as_f64().or_else(|| v.as_str()?.trim().parse().ok())?;
    n.is_finite().then_some(n)
}

fn positive(v: &Value) -> Option<f64> {
    let n = if let Some((num, den)) = v.as_str().and_then(|s| s.split_once('/')) {
        let num: f64 = num.trim().parse().ok()?;
        let den: f64 = den.trim().parse().ok()?;
        if num <= 0.0 || den <= 0.0 {
            return None;
        }
        num / den
    } else {
        number(v)?
    };
    (n.is_finite() && n > 0.0).then_some(n)
}

fn unsigned(v: &Value) -> Option<u32> {
    match v {
        Value::Number(n) => u32::try_from(n.as_u64()?).ok(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

fn capture_date(tags: &Tags) -> Option<PhotoDate> {
    for (tag, offset_tag, subsec_tag) in [
        (
            "ExifIFD:DateTimeOriginal",
            "ExifIFD:OffsetTimeOriginal",
            "ExifIFD:SubSecTimeOriginal",
        ),
        (
            "XMP-exif:DateTimeOriginal",
            "XMP-exifEX:OffsetTimeOriginal",
            "XMP-exif:SubSecTimeOriginal",
        ),
        ("XMP-photoshop:DateCreated", "", ""),
    ] {
        if let Some(raw) = tags.get(tag).and_then(Value::as_str) {
            let offset = tags.get(offset_tag).and_then(Value::as_str);
            if let Some(mut date) = parse_date(raw, offset, DateSource::CaptureTag(tag)) {
                if date.local.len() == 19 {
                    if let Some(subsec) = tags
                        .get(subsec_tag)
                        .and_then(|v| {
                            v.as_str()
                                .map(str::to_owned)
                                .or_else(|| v.as_u64().map(|n| n.to_string()))
                        })
                        .filter(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit()))
                    {
                        date.local.push('.');
                        date.local.push_str(&subsec);
                    }
                }
                return Some(date);
            }
        }
    }
    let day = tags.get("IPTC:DateCreated")?.as_str()?;
    let source = || DateSource::CaptureTag("IPTC:DateCreated");
    tags.get("IPTC:TimeCreated")
        .and_then(Value::as_str)
        .and_then(|time| parse_date(&format!("{day}T{time}"), None, source()))
        .or_else(|| parse_date(day, None, source()))
}

fn parse_date(raw: &str, offset_tag: Option<&str>, source: DateSource) -> Option<PhotoDate> {
    let raw = raw.trim();
    let day = raw.get(..10)?;
    let separator = day.as_bytes()[4];
    if !matches!(separator, b':' | b'-')
        || day.as_bytes()[7] != separator
        || !day
            .bytes()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
        || day.starts_with("0000")
    {
        return None;
    }
    let mut local = day.replace(':', "-");
    NaiveDate::parse_from_str(&local, "%Y-%m-%d").ok()?;
    let mut offset = None;
    if raw.len() > 10 {
        if !matches!(raw.as_bytes()[10], b' ' | b'T') {
            return None;
        }
        let time = &raw[11..];
        let split = time.find(['Z', '+', '-']).unwrap_or(time.len());
        let (clock, suffix) = time.split_at(split);
        let (hms, fraction) = clock.split_once('.').unwrap_or((clock, ""));
        if hms.len() != 8 || clock.ends_with('.') || !fraction.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        NaiveTime::parse_from_str(hms, "%H:%M:%S").ok()?;
        local.push('T');
        local.push_str(clock);
        if !suffix.is_empty() {
            offset = utc_offset(suffix);
        }
    }
    Some(PhotoDate {
        local,
        offset: offset.or_else(|| offset_tag.and_then(utc_offset)),
        source,
    })
}

fn utc_offset(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw == "Z" {
        return Some("+00:00".into());
    }
    let sign = raw.chars().next()?;
    if !matches!(sign, '+' | '-') {
        return None;
    }
    let (hh, mm) = match raw.len() {
        5 => (raw.get(1..3)?, raw.get(3..5)?),
        6 if raw.as_bytes()[3] == b':' => (raw.get(1..3)?, raw.get(4..6)?),
        _ => return None,
    };
    if !hh.bytes().chain(mm.bytes()).all(|b| b.is_ascii_digit())
        || hh.parse::<u8>().ok()? > 23
        || mm.parse::<u8>().ok()? > 59
    {
        return None;
    }
    Some(format!("{sign}{hh}:{mm}"))
}

fn gps(tags: &Tags) -> Option<GpsMetadata> {
    for group in ["GPS", "XMP-exif", "Composite"] {
        let tag = |name| tags.get(&format!("{group}:{name}"));
        let lat = tag("GPSLatitude");
        let lon = tag("GPSLongitude");
        let ns = tag("GPSLatitudeRef");
        let ew = tag("GPSLongitudeRef");
        if lat.is_none() && lon.is_none() && ns.is_none() && ew.is_none() {
            continue;
        }
        let signed = group != "GPS"; // XMP/Composite peuvent porter un signe sans référence
        let (lat_angle, lat_ref) = axis(lat, ns, "N", "S", signed);
        let (lon_angle, lon_ref) = axis(lon, ew, "E", "W", signed);
        let decimal_degrees =
            normalize_gps(lat_angle, lat_ref.as_deref(), lon_angle, lon_ref.as_deref())
                .ok()
                .flatten();
        return Some(GpsMetadata {
            group,
            raw_latitude: lat.cloned(),
            raw_longitude: lon.cloned(),
            raw_latitude_ref: ns.cloned(),
            raw_longitude_ref: ew.cloned(),
            decimal_degrees,
        });
    }
    None
}

/// Prépare un axe pour `normalize_gps` ; une référence illisible devient "?" (rejetée).
fn axis(
    value: Option<&Value>,
    reference: Option<&Value>,
    plus: &str,
    minus: &str,
    signed: bool,
) -> (Option<Angle>, Option<String>) {
    let n = value.and_then(number);
    let reference = match reference {
        Some(Value::Null) | None => None,
        Some(r) => Some(r.as_str().unwrap_or("?").to_owned()),
    };
    match (n, reference) {
        (Some(n), None) if signed => {
            let r = if n < 0.0 { minus } else { plus };
            (Some(Angle::Decimal(n.abs())), Some(r.to_owned()))
        }
        (n, r) => (n.map(Angle::Decimal), r),
    }
}

fn keywords(tags: &Tags) -> Vec<String> {
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    for value in ["IPTC:Keywords", "XMP-dc:Subject"]
        .iter()
        .filter_map(|name| tags.get(*name))
    {
        let values = value
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_else(|| std::slice::from_ref(value));
        for keyword in values.iter().filter_map(Value::as_str).filter_map(clean) {
            if seen.insert(keyword.to_lowercase()) {
                result.push(keyword.to_owned());
            }
        }
    }
    result
}
