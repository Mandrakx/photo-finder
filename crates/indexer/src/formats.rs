use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PhotoFormat {
    Jpeg,
    Png,
    Webp,
    Tiff,
    Heic,
    Cr2,
    Cr3,
    Nef,
    Arw,
    Raf,
    Dng,
}

impl PhotoFormat {
    pub(crate) fn from_path(path: &Path) -> Option<Self> {
        let name = path.file_name()?.to_str()?;
        if name.starts_with(".~") || name.starts_with("~$") || name.ends_with('~') {
            return None;
        }
        let stem_extension = Path::new(path.file_stem()?)
            .extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_lowercase);
        if matches!(
            stem_extension.as_deref(),
            Some("tmp" | "part" | "partial" | "download" | "crdownload")
        ) {
            return None;
        }
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        Some(match extension.as_str() {
            "jpg" | "jpeg" => Self::Jpeg,
            "png" => Self::Png,
            "webp" => Self::Webp,
            "tif" | "tiff" => Self::Tiff,
            "heic" | "heif" => Self::Heic,
            "cr2" => Self::Cr2,
            "cr3" => Self::Cr3,
            "nef" => Self::Nef,
            "arw" => Self::Arw,
            "raf" => Self::Raf,
            "dng" => Self::Dng,
            _ => return None,
        })
    }

    pub(crate) fn matches_header(self, header: &[u8]) -> bool {
        let classic_tiff = header.starts_with(b"II*\0") || header.starts_with(b"MM\0*");
        match self {
            Self::Jpeg => header.starts_with(b"\xff\xd8\xff"),
            Self::Png => header.starts_with(b"\x89PNG\r\n\x1a\n"),
            Self::Webp => {
                header.starts_with(b"RIFF")
                    && header.get(8..12) == Some(b"WEBP")
                    && matches!(header.get(12..16), Some(b"VP8 " | b"VP8L" | b"VP8X"))
            }
            Self::Tiff | Self::Nef | Self::Arw | Self::Dng => {
                classic_tiff
                    || header.starts_with(b"II+\0\x08\0\0\0")
                    || header.starts_with(b"MM\0+\0\x08\0\0")
            }
            Self::Heic => iso_brand(
                header,
                &[b"heic", b"heix", b"heim", b"heis", b"hevc", b"hevx"],
            ),
            Self::Cr2 => header.starts_with(b"II*\0") && header.get(8..12) == Some(b"CR\x02\0"),
            Self::Cr3 => iso_brand(header, &[b"crx "]),
            Self::Raf => header.starts_with(b"FUJIFILMCCD-RAW "),
        }
    }
}

fn iso_brand(header: &[u8], accepted: &[&[u8; 4]]) -> bool {
    let Some(size) = header.get(..4) else {
        return false;
    };
    if header.get(4..8) != Some(b"ftyp") {
        return false;
    }
    let (size, payload_start) = match u32::from_be_bytes(size.try_into().unwrap()) {
        1 => {
            let Some(extended) = header.get(8..16) else {
                return false;
            };
            (u64::from_be_bytes(extended.try_into().unwrap()), 16)
        }
        size => (u64::from(size), 8),
    };
    let Some(payload) = usize::try_from(size)
        .ok()
        .and_then(|end| header.get(payload_start..end))
    else {
        return false;
    };
    if payload.len() < 8 || !payload.len().is_multiple_of(4) {
        return false;
    }
    let matches = |brand: &[u8]| accepted.iter().any(|candidate| brand == *candidate);
    matches(&payload[..4]) || payload[8..].chunks_exact(4).any(matches)
}
