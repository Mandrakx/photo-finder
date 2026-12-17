//! Aperçu JPEG intégré des RAW, extrait des octets déjà lus. Aucune écriture, aucun décodeur natif.
use super::{complete_jpeg, DecodeError};

const MAX_IFDS: usize = 32;

/// Renvoie le plus grand JPEG complet intégré. `Unsupported` si le modèle n’en expose aucun.
pub(super) fn preview(bytes: &[u8]) -> Result<Vec<u8>, DecodeError> {
    let mut found: Vec<&[u8]> = Vec::new();
    if bytes.starts_with(b"FUJIFILMCCD-RAW") {
        // RAF : décalage et taille du JPEG en gros-boutiste aux octets 84 et 88.
        let word = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
        if let (Some(start), Some(len)) = (word(84), word(88)) {
            found.extend(slice(bytes, start, len));
        }
    } else {
        let tiff = Tiff::new(bytes).ok_or(DecodeError::Unsupported)?;
        let mut queue = vec![tiff.u32(4).ok_or(DecodeError::Unsupported)?];
        let mut seen = 0;
        while let Some(offset) = queue.pop() {
            seen += 1;
            if offset == 0 || seen > MAX_IFDS {
                continue;
            }
            tiff.ifd(offset, &mut queue, &mut found);
        }
    }
    found
        .into_iter()
        .filter(|jpeg| complete_jpeg(jpeg))
        .max_by_key(|jpeg| jpeg.len())
        .map(<[u8]>::to_vec)
        .ok_or(DecodeError::Unsupported)
}

fn slice(bytes: &[u8], start: u32, len: u32) -> Option<&[u8]> {
    let start = start as usize;
    bytes.get(start..start.checked_add(len as usize)?)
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

    /// Valeurs SHORT/LONG d’une entrée, plafonnées à 16.
    fn values(&self, entry: usize) -> Vec<u32> {
        let (Some(kind), Some(count)) = (self.u16(entry + 2), self.u32(entry + 4)) else {
            return Vec::new();
        };
        let size = match kind {
            3 => 2,
            4 => 4,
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

    fn ifd<'b>(&'b self, offset: u32, queue: &mut Vec<u32>, found: &mut Vec<&'a [u8]>) {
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
        for (at, len) in [(jpeg_at, jpeg_len), (strip_at, strip_len)] {
            if let Some(data) = at.zip(len).and_then(|(a, l)| slice(self.bytes, a, l)) {
                found.push(data);
            }
        }
        // IFD suivant (IFD1 : miniature).
        if let Some(next) = self.u32(base + 2 + usize::from(n) * 12) {
            queue.push(next);
        }
    }
}
