//! Décodage RAW à partir des octets déjà lus.
use std::cmp::Reverse;
use std::collections::HashSet;
use std::io::Cursor;

use image::codecs::jpeg::JpegDecoder;
use image::{DynamicImage, ImageDecoder, ImageFormat};

use super::{complete_jpeg, decode_image, DecodeError};
use crate::PhotoFormat;

const MAX_IFDS: usize = 32;

pub(super) fn decode(
    bytes: &[u8],
    format: PhotoFormat,
    edge: Option<u32>,
) -> Result<DynamicImage, DecodeError> {
    decode_with_fallback(bytes, format, edge, |_, _, _| {
        // Le raccordement LibRaw utilisera le tampon mémoire, avec sortie orientée et bornée.
        Err(DecodeError::Unsupported)
    })
}

fn decode_with_fallback(
    bytes: &[u8],
    format: PhotoFormat,
    edge: Option<u32>,
    fallback: impl FnOnce(&[u8], PhotoFormat, Option<u32>) -> Result<DynamicImage, DecodeError>,
) -> Result<DynamicImage, DecodeError> {
    let preview = if format == PhotoFormat::Cr3 {
        Err(DecodeError::Unsupported)
    } else {
        decode_preview(bytes)
    };
    if preview
        .as_ref()
        .is_ok_and(|image| edge.is_none_or(|edge| image.width().max(image.height()) >= edge))
    {
        return preview;
    }

    match fallback(bytes, format, edge) {
        // Préserver l’aperçu plus petit quand le décodage du RAW est indisponible.
        Err(DecodeError::Unsupported) => preview,
        result => result,
    }
}

fn decode_preview(bytes: &[u8]) -> Result<DynamicImage, DecodeError> {
    let mut error = DecodeError::Unsupported;
    let mut previews: Vec<_> = embedded_jpegs(bytes)
        .into_iter()
        .filter_map(|candidate| {
            let jpeg = match candidate {
                Ok(jpeg) => jpeg,
                Err(cause) => {
                    error = cause;
                    return None;
                }
            };
            if !complete_jpeg(jpeg) {
                error = DecodeError::InvalidImage;
                return None;
            }
            match JpegDecoder::new(Cursor::new(jpeg)) {
                Ok(decoder) => {
                    let (width, height) = decoder.dimensions();
                    Some((
                        width.max(height),
                        u64::from(width) * u64::from(height),
                        jpeg,
                    ))
                }
                Err(cause) => {
                    error = cause.into();
                    None
                }
            }
        })
        .collect();
    previews.sort_by_key(|&(edge, area, _)| Reverse((edge, area)));
    for (_, _, jpeg) in previews {
        match decode_image(jpeg, ImageFormat::Jpeg, None) {
            Ok(image) => return Ok(image),
            Err(cause) => error = cause,
        }
    }
    Err(error)
}

fn embedded_jpegs(bytes: &[u8]) -> Vec<Result<&[u8], DecodeError>> {
    let mut found = Vec::new();
    if bytes.starts_with(b"FUJIFILMCCD-RAW") {
        // RAF : décalage et taille du JPEG en gros-boutiste aux octets 84 et 88.
        let word = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
        if let (Some(start), Some(len)) = (word(84), word(88)) {
            found.extend(declared_jpeg(bytes, start, len));
        }
    } else if let Some(tiff) = Tiff::new(bytes) {
        let mut queue: Vec<_> = tiff.u32(4).into_iter().collect();
        let mut visited = HashSet::new();
        // Une référence répétée ne doit pas épuiser le budget avant les autres aperçus.
        while visited.len() < MAX_IFDS {
            let Some(offset) = queue.pop() else { break };
            if offset != 0 && visited.insert(offset) {
                tiff.ifd(offset, &mut queue, &mut found);
            }
        }
    }
    found
}

fn declared_jpeg(bytes: &[u8], start: u32, len: u32) -> Option<Result<&[u8], DecodeError>> {
    // Deux champs à zéro indiquent une absence d’aperçu.
    if start == 0 && len == 0 {
        return None;
    }
    let jpeg = bytes
        .get(start as usize..)
        .and_then(|tail| tail.get(..len as usize))
        .filter(|jpeg| jpeg.starts_with(&[0xff, 0xd8]));
    Some(jpeg.ok_or(DecodeError::InvalidImage))
}

struct Tiff<'a> {
    bytes: &'a [u8],
    big: bool,
}

impl<'a> Tiff<'a> {
    fn new(bytes: &'a [u8]) -> Option<Self> {
        let big = match bytes.get(..4)? {
            b"II*\0" | b"IIRO" | b"IIU\0" => false, // CR2, ORF, RW2 : variantes d’en-tête courantes
            b"MM\0*" => true,
            _ => return None,
        };
        Some(Self { bytes, big })
    }

    fn u16(&self, at: usize) -> Option<u16> {
        let b: [u8; 2] = self.bytes.get(at..at.checked_add(2)?)?.try_into().ok()?;
        Some(if self.big {
            u16::from_be_bytes(b)
        } else {
            u16::from_le_bytes(b)
        })
    }

    fn u32(&self, at: usize) -> Option<u32> {
        let b: [u8; 4] = self.bytes.get(at..at.checked_add(4)?)?.try_into().ok()?;
        Some(if self.big {
            u32::from_be_bytes(b)
        } else {
            u32::from_le_bytes(b)
        })
    }

    /// Valeurs SHORT/LONG ou pointeurs SubIFDs, plafonnés à 16.
    fn values(&self, entry: usize) -> Vec<u32> {
        let (Some(kind), Some(count)) = (self.u16(entry + 2), self.u32(entry + 4)) else {
            return Vec::new();
        };
        let size = match kind {
            3 => 2,
            4 => 4,
            13 if self.u16(entry) == Some(0x014a) => 4, // Type IFD des pointeurs SubIFDs.
            _ => return Vec::new(),
        };
        let count = (count as usize).min(16);
        let start = if count * size <= 4 {
            entry + 8
        } else {
            match self.u32(entry + 8) {
                Some(offset) => offset as usize,
                None => return Vec::new(),
            }
        };
        (0..count)
            .map_while(|i| {
                let at = start.checked_add(i * size)?;
                if size == 2 {
                    self.u16(at).map(u32::from)
                } else {
                    self.u32(at)
                }
            })
            .collect()
    }

    fn ifd(
        &self,
        offset: u32,
        queue: &mut Vec<u32>,
        found: &mut Vec<Result<&'a [u8], DecodeError>>,
    ) {
        let base = offset as usize;
        let Some(n) = self.u16(base) else { return };
        let (mut jpeg_at, mut jpeg_len, mut strip_at, mut strip_len) = (None, None, None, None);
        for i in 0..usize::from(n) {
            let entry = base + 2 + i * 12;
            let first = self.values(entry).first().copied();
            match self.u16(entry) {
                Some(0x0201) => jpeg_at = first,
                Some(0x0202) => jpeg_len = first,
                Some(0x0111) => strip_at = first,
                Some(0x0117) => strip_len = first,
                Some(0x014a) => queue.extend(self.values(entry)),
                _ => {}
            }
        }
        match (jpeg_at, jpeg_len) {
            (Some(at), Some(len)) => found.extend(declared_jpeg(self.bytes, at, len)),
            (Some(value), None) | (None, Some(value)) if value != 0 => {
                found.push(Err(DecodeError::InvalidImage));
            }
            _ => {}
        }
        // Une bande TIFF peut contenir des pixels RAW sans aperçu JPEG.
        if let Some((at, len)) = strip_at.zip(strip_len).filter(|&(at, len)| {
            len >= 2
                && self
                    .bytes
                    .get(at as usize..)
                    .is_some_and(|tail| tail.starts_with(&[0xff, 0xd8]))
        }) {
            found.extend(declared_jpeg(self.bytes, at, len));
        }
        // IFD suivant (IFD1 : miniature).
        if let Some(next) = self.u32(base + 2 + usize::from(n) * 12) {
            queue.push(next);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::codecs::jpeg::JpegEncoder;
    use image::ExtendedColorType;

    fn synthetic_raf() -> Vec<u8> {
        let mut jpeg = Vec::new();
        JpegEncoder::new(&mut jpeg)
            .encode(&[120; 32 * 16], 32, 16, ExtendedColorType::L8)
            .unwrap();
        let mut raf = b"FUJIFILMCCD-RAW ".to_vec();
        raf.resize(84, 0);
        raf.extend(92u32.to_be_bytes());
        raf.extend((jpeg.len() as u32).to_be_bytes());
        raf.extend(jpeg);
        raf
    }

    #[test]
    fn sufficient_preview_skips_raw_decoding() {
        let raf = synthetic_raf();
        for edge in [None, Some(32)] {
            let image = decode_with_fallback(&raf, PhotoFormat::Raf, edge, |_, _, _| {
                panic!("l’aperçu suffit")
            })
            .unwrap();
            assert_eq!((image.width(), image.height()), (32, 16));
        }
    }

    #[test]
    fn insufficient_or_missing_preview_uses_raw_decoding() {
        let raf = synthetic_raf();
        let truncated = &raf[..raf.len() - 2];
        let cr3 = b"\0\0\0\x10ftypcrx \0\0\0\0";
        for (raw, format) in [
            (raf.as_slice(), PhotoFormat::Raf),
            (truncated, PhotoFormat::Raf),
            (&raf[..92], PhotoFormat::Raf),
            (&raf[..93], PhotoFormat::Raf),
            (cr3.as_slice(), PhotoFormat::Cr3),
        ] {
            let image = decode_with_fallback(raw, format, Some(64), |bytes, kind, edge| {
                assert_eq!(bytes, raw);
                assert_eq!(kind, format);
                assert_eq!(edge, Some(64));
                Ok(DynamicImage::new_rgb8(64, 32))
            })
            .unwrap();
            assert_eq!((image.width(), image.height()), (64, 32));
        }
        for cut in [&raf[..92], &raf[..93]] {
            assert_eq!(
                decode(cut, PhotoFormat::Raf, Some(64)).unwrap_err(),
                DecodeError::InvalidImage
            );
        }
    }

    #[test]
    fn raw_decoding_error_is_reported() {
        let error =
            decode_with_fallback(&synthetic_raf(), PhotoFormat::Raf, Some(64), |_, _, _| {
                Err(DecodeError::InvalidImage)
            })
            .unwrap_err();
        assert_eq!(error, DecodeError::InvalidImage);
    }

    #[test]
    fn incomplete_tiff_preview_still_tries_raw_decoding() {
        // IFD0 : offset JPEG renseigné, champ de longueur absent.
        let bytes = b"II*\0\x08\0\0\0\x01\0\x01\x02\x04\0\x01\0\0\0\x1a\0\0\0\0\0\0\0";
        let image = decode_with_fallback(bytes, PhotoFormat::Nef, Some(64), |raw, format, edge| {
            assert_eq!(raw, bytes);
            assert_eq!(format, PhotoFormat::Nef);
            assert_eq!(edge, Some(64));
            Ok(DynamicImage::new_rgb8(64, 32))
        })
        .unwrap();
        assert_eq!((image.width(), image.height()), (64, 32));
    }
}
