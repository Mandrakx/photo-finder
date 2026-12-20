mod heic;
mod raw;
pub use heic::heic_available;
use std::fmt;
use std::io::{Cursor, Read};

use image::codecs::jpeg::JpegEncoder;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};
use source_access::{open_original, OriginalReader, SourceRef};

use crate::{ExactFingerprint, PhotoFormat};

pub const THUMBNAIL_EDGE: u32 = 320;
const MAX_INPUT: u64 = 128 * 1024 * 1024;
const MAX_DIMENSION: u32 = 32_768;
const PIXEL_BUDGET: u64 = 512 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecodeError {
    Read,
    Unsupported,
    InvalidImage,
    LimitExceeded,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Read => "Lecture de la photo impossible.",
            Self::Unsupported => "Format non pris en charge par ce décodeur.",
            Self::InvalidImage => "Image endommagée ou incomplète.",
            Self::LimitExceeded => "Image trop volumineuse pour le décodage.",
        })
    }
}

impl std::error::Error for DecodeError {}

impl From<image::ImageError> for DecodeError {
    fn from(error: image::ImageError) -> Self {
        match error {
            image::ImageError::Limits(_) => Self::LimitExceeded,
            image::ImageError::Unsupported(_) => Self::Unsupported,
            _ => Self::InvalidImage,
        }
    }
}

/// Lit une seule photo. Les pixels retournés ont déjà leur orientation d’affichage.
pub fn decode_original(
    source: &SourceRef,
    format: PhotoFormat,
) -> Result<DynamicImage, DecodeError> {
    let (original, metadata) = open_original(source).map_err(|_| DecodeError::Read)?;
    decode(original, metadata.len(), format, None, None)
}

/// Produit une vignette JPEG sans métadonnées à partir des octets exacts catalogués.
pub fn thumbnail_original(
    source: &SourceRef,
    format: PhotoFormat,
    fingerprint: ExactFingerprint,
) -> Result<Vec<u8>, DecodeError> {
    render_original(source, format, fingerprint, DisplaySize::Thumbnail)
}

#[derive(Clone, Copy)]
pub enum DisplaySize {
    Thumbnail,
    Preview,
}

/// Produit un JPEG orienté, sans métadonnées ni agrandissement des petites images.
pub fn render_original(
    source: &SourceRef,
    format: PhotoFormat,
    fingerprint: ExactFingerprint,
    size: DisplaySize,
) -> Result<Vec<u8>, DecodeError> {
    let (original, metadata) = open_original(source).map_err(|_| DecodeError::Read)?;
    render_opened_original(original, metadata.len(), format, fingerprint, size)
}

/// Produit le même JPEG à partir du flux déjà vérifié par le catalogue.
pub fn render_opened_original(
    original: OriginalReader,
    len: u64,
    format: PhotoFormat,
    fingerprint: ExactFingerprint,
    size: DisplaySize,
) -> Result<Vec<u8>, DecodeError> {
    let edge = match size {
        DisplaySize::Thumbnail => THUMBNAIL_EDGE,
        DisplaySize::Preview => 1600,
    };
    let image = decode(original, len, format, Some(fingerprint), Some(edge))?;
    let image = if image.width().max(image.height()) > edge {
        image.thumbnail(edge, edge)
    } else {
        image
    };
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 82).encode_image(&image.to_rgb8())?;
    Ok(jpeg)
}

fn decode(
    mut original: OriginalReader,
    len: u64,
    format: PhotoFormat,
    fingerprint: Option<ExactFingerprint>,
    edge: Option<u32>,
) -> Result<DynamicImage, DecodeError> {
    if len > MAX_INPUT {
        return Err(DecodeError::LimitExceeded);
    }
    if fingerprint.is_some_and(|expected| expected.byte_size != len) {
        return Err(DecodeError::Read);
    }
    // Le même handle Windows exclut les écritures concurrentes pendant la lecture.
    let mut bytes = vec![0; len as usize];
    original
        .read_exact(&mut bytes)
        .map_err(|_| DecodeError::Read)?;
    drop(original);
    if fingerprint.is_some_and(|expected| expected.blake3 != *blake3::hash(&bytes).as_bytes()) {
        return Err(DecodeError::Read);
    }
    let codec = match format {
        PhotoFormat::Jpeg => ImageFormat::Jpeg,
        PhotoFormat::Png => ImageFormat::Png,
        PhotoFormat::Webp => ImageFormat::WebP,
        PhotoFormat::Tiff => ImageFormat::Tiff,
        PhotoFormat::Heic if format.matches_header(&bytes) => return heic::decode(&bytes, edge),
        PhotoFormat::Heic => return Err(DecodeError::InvalidImage),
        PhotoFormat::Cr2
        | PhotoFormat::Cr3
        | PhotoFormat::Nef
        | PhotoFormat::Arw
        | PhotoFormat::Dng
        | PhotoFormat::Raf => return raw::decode(&bytes, format, edge),
    };
    let png_orientation = match codec {
        ImageFormat::Jpeg if !complete_jpeg(&bytes) => return Err(DecodeError::InvalidImage),
        ImageFormat::Png => Some(png_orientation(&bytes).ok_or(DecodeError::InvalidImage)?),
        ImageFormat::WebP => {
            let size = webp_size(&bytes).ok_or(DecodeError::InvalidImage)?;
            bytes.truncate(size);
            None
        }
        _ => None,
    };

    decode_image(&bytes, codec, png_orientation)
}

fn decode_image(
    bytes: &[u8],
    codec: ImageFormat,
    orientation: Option<Orientation>,
) -> Result<DynamicImage, DecodeError> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_DIMENSION);
    limits.max_image_height = Some(MAX_DIMENSION);
    limits.max_alloc = Some(PIXEL_BUDGET);
    let mut reader = ImageReader::with_format(Cursor::new(bytes), codec);
    reader.limits(limits.clone());
    let mut decoder = reader.into_decoder()?;
    // Réserver la sortie et un second tampon pour les rotations à 90°.
    limits.reserve(decoder.total_bytes())?;
    limits.reserve(decoder.total_bytes())?;
    decoder.set_limits(limits)?;
    let orientation = match orientation {
        Some(value) => value,
        None => decoder.orientation()?,
    };
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    Ok(image)
}

// Le codec JPEG tolère un scan incomplet. Chercher EOI hors des segments
// de métadonnées, qui peuvent eux-mêmes contenir un JPEG miniature.
fn complete_jpeg(bytes: &[u8]) -> bool {
    let Some(mut tail) = bytes.strip_prefix(&[0xff, 0xd8]) else {
        return false;
    };
    while let Some(marker) = tail.iter().position(|&b| b == 0xff) {
        tail = &tail[marker + 1..];
        let Some(code) = tail.iter().position(|&b| b != 0xff) else {
            break;
        };
        let marker = tail[code];
        tail = &tail[code + 1..];
        match marker {
            0xd9 => return true,
            0 | 1 | 0xd0..=0xd7 => (),
            _ => {
                let Some(&[a, b]) = tail.first_chunk() else {
                    break;
                };
                let size = usize::from(u16::from_be_bytes([a, b]));
                if size < 2 || size > tail.len() {
                    break;
                }
                tail = &tail[size..];
            }
        }
    }
    false
}

// Le bloc eXIf peut suivre les pixels. Le lecteur PNG du codec arrête
// l’inspection des métadonnées au premier IDAT.
fn png_orientation(bytes: &[u8]) -> Option<Orientation> {
    let mut chunks = bytes.strip_prefix(b"\x89PNG\r\n\x1a\n")?;
    let mut orientation = Orientation::NoTransforms;
    while chunks.len() >= 12 {
        let size = u32::from_be_bytes(chunks[..4].try_into().ok()?) as usize;
        if size > chunks.len() - 12 {
            break;
        }
        match &chunks[4..8] {
            b"IEND" => return (size == 0).then_some(orientation),
            b"eXIf" => {
                orientation = Orientation::from_exif_chunk(&chunks[8..8 + size])
                    .unwrap_or(Orientation::NoTransforms);
            }
            _ => (),
        }
        chunks = &chunks[12 + size..];
    }
    None
}

// Contrôler les longueurs RIFF avant que le codec réserve les données EXIF.
fn webp_size(bytes: &[u8]) -> Option<usize> {
    if !bytes.starts_with(b"RIFF") || bytes.get(8..12) != Some(b"WEBP") {
        return None;
    }
    let size = u32::from_le_bytes(bytes[4..8].try_into().ok()?) as usize;
    if size < 4 || size > bytes.len() - 8 {
        return None;
    }
    valid_webp_chunks(&bytes[12..8 + size], true).then_some(8 + size)
}

fn valid_webp_chunks(mut chunks: &[u8], allow_frames: bool) -> bool {
    while chunks.len() >= 8 {
        let size = u32::from_le_bytes(chunks[4..8].try_into().unwrap()) as usize;
        if size > chunks.len() - 8 {
            return false;
        }
        let padded = size + size % 2;
        if padded > chunks.len() - 8 {
            return false;
        }
        if &chunks[..4] == b"ANMF"
            && (!allow_frames || size < 16 || !valid_webp_chunks(&chunks[24..8 + size], false))
        {
            return false;
        }
        chunks = &chunks[8 + padded..];
    }
    chunks.is_empty()
}
