use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, ImageEncoder};
use photo_finder_indexer::decode::{
    decode_original, render_original, thumbnail_original, DecodeError, DisplaySize,
};
use photo_finder_indexer::{ExactFingerprint, PhotoFormat};
use source_access::{create_output, RootRegistry, SourceRef};

fn fixture(files: &[(&str, &[u8])]) -> PathBuf {
    static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);

    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = manifest.join("target");
    let setup = RootRegistry::new(&[], &[]).unwrap();
    let _manifest_guard = setup.writable_root(manifest).unwrap();
    match fs::create_dir(&target) {
        Ok(()) => (),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => (),
        Err(error) => panic!("{error}"),
    }
    let _guard = setup.writable_root(&target).unwrap();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let sequence = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
    let source = target.join(format!("idx-008-{}-{nonce}-{sequence}", std::process::id()));
    fs::create_dir(&source).unwrap();
    let root = setup.writable_root(&source).unwrap();
    for (name, bytes) in files {
        create_output(&root, name)
            .unwrap()
            .write_all(bytes)
            .unwrap();
    }
    source
}

fn jpeg(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let pixels = vec![120; (width * height) as usize];
    JpegEncoder::new_with_quality(&mut bytes, 90)
        .write_image(&pixels, width, height, ExtendedColorType::L8)
        .unwrap();
    bytes
}

fn ifd(entries: &[(u16, u32)], next: u32) -> Vec<u8> {
    let mut out = (entries.len() as u16).to_le_bytes().to_vec();
    for (tag, value) in entries {
        out.extend(tag.to_le_bytes());
        out.extend(4u16.to_le_bytes());
        out.extend(1u32.to_le_bytes());
        out.extend(value.to_le_bytes());
    }
    out.extend(next.to_le_bytes());
    out
}

/// TIFF little-endian : IFD0 (miniature + pointeur SubIFD) -> SubIFD (grand aperçu).
fn raw(small: &[u8], large: Option<&[u8]>) -> Vec<u8> {
    let (sub_at, small_at) = (8 + 42, 8 + 42 + 30);
    let large_at = small_at + small.len() as u32;
    let sub = if large.is_some() { sub_at } else { 0 };
    let mut out = b"II*\0\x08\0\0\0".to_vec();
    out.extend(ifd(
        &[
            (0x014a, sub),
            (0x0201, small_at),
            (0x0202, small.len() as u32),
        ],
        0,
    ));
    let (at, len) = large.map_or((0, 0), |l| (large_at, l.len() as u32));
    out.extend(ifd(&[(0x0201, at), (0x0202, len)], 0));
    out.extend(small);
    out.extend(large.unwrap_or_default());
    out
}

fn open(files: &[(&str, &[u8])], name: &str) -> SourceRef {
    SourceRef::from_path(fixture(files).join(name)).unwrap()
}

#[test]
fn picks_the_largest_embedded_preview() {
    let (mut small, large) = (jpeg(8, 4), jpeg(32, 16));
    // Un segment de commentaire rend le JPEG miniature plus lourd que le grand aperçu.
    let comment = [0xff, 0xfe, 0x04, 0x02].into_iter().chain([b' '; 1024]);
    small.splice(2..2, comment);
    assert!(small.len() > large.len());
    for sub_ifd_type in [4u16, 13] {
        let mut bytes = raw(&small, Some(&large));
        // Type de la première entrée d’IFD0 (SubIFDs) : LONG ou IFD.
        let type_offset = 8 + 2 + 2;
        bytes[type_offset..type_offset + 2].copy_from_slice(&sub_ifd_type.to_le_bytes());
        let file = open(&[("a.nef", &bytes)], "a.nef");
        let image = decode_original(&file, PhotoFormat::Nef).unwrap();
        assert_eq!((image.width(), image.height()), (32, 16), "{sub_ifd_type}");
    }
}

#[test]
fn falls_back_to_the_only_preview() {
    let file = open(&[("a.dng", &raw(&jpeg(8, 4), None))], "a.dng");
    let image = decode_original(&file, PhotoFormat::Dng).unwrap();
    assert_eq!((image.width(), image.height()), (8, 4));
}

#[test]
fn repeated_ifd_does_not_hide_the_larger_preview() {
    let (small, large) = (jpeg(8, 4), jpeg(640, 320));
    let mut bytes = raw(&small, Some(&large));
    // L’IFD suivant revient à l’IFD0. Le SubIFD contient toujours un aperçu valide.
    let next_ifd = 8 + 2 + 3 * 12;
    bytes[next_ifd..next_ifd + 4].copy_from_slice(&8u32.to_le_bytes());
    let file = open(&[("repeated-ifd.nef", &bytes)], "repeated-ifd.nef");
    let fingerprint = ExactFingerprint {
        byte_size: bytes.len() as u64,
        blake3: *blake3::hash(&bytes).as_bytes(),
    };
    let rendered = thumbnail_original(&file, PhotoFormat::Nef, fingerprint).unwrap();
    let image = image::load_from_memory_with_format(&rendered, image::ImageFormat::Jpeg).unwrap();
    assert_eq!((image.width(), image.height()), (320, 160));
}

#[test]
fn rendered_preview_keeps_small_jpeg_when_raw_decoding_is_unavailable() {
    let bytes = raw(&jpeg(32, 16), None);
    let file = open(&[("a.dng", &bytes)], "a.dng");
    let fingerprint = ExactFingerprint {
        byte_size: bytes.len() as u64,
        blake3: *blake3::hash(&bytes).as_bytes(),
    };
    let jpeg = render_original(&file, PhotoFormat::Dng, fingerprint, DisplaySize::Preview).unwrap();
    let image = image::load_from_memory(&jpeg).unwrap();
    assert_eq!((image.width(), image.height()), (32, 16));
}

#[test]
fn reports_unsupported_without_preview_or_with_foreign_bytes() {
    let mut bare = b"II*\0\x08\0\0\0".to_vec();
    bare.extend(ifd(&[], 0));
    let mut raw_strip = bare[..8].to_vec();
    raw_strip.extend(ifd(&[(0x0111, 38), (0x0117, 4)], 0));
    raw_strip.extend([20, 40, 60, 80]);
    let files: [(&str, &[u8]); 5] = [
        ("bare.arw", &bare),
        ("pixels.dng", &raw_strip),
        ("cr3.cr3", b"\0\0\0\x18ftypcrx \0\0\0\0"),
        (
            "loop.cr2",
            b"II*\0\x08\0\0\0\x01\0\x4a\x01\x04\0\x01\0\0\0\x08\0\0\0\x08\0\0\0",
        ),
        ("foreign.dng", b"un autre format"),
    ];
    let dir = fixture(&files);
    let formats = [
        PhotoFormat::Arw,
        PhotoFormat::Dng,
        PhotoFormat::Cr3,
        PhotoFormat::Cr2,
        PhotoFormat::Dng,
    ];
    for ((name, bytes), format) in files.into_iter().zip(formats) {
        let file = SourceRef::from_path(dir.join(name)).unwrap();
        assert_eq!(
            decode_original(&file, format).unwrap_err(),
            DecodeError::Unsupported,
            "{name}"
        );
        let fingerprint = ExactFingerprint {
            byte_size: bytes.len() as u64,
            blake3: *blake3::hash(bytes).as_bytes(),
        };
        assert_eq!(
            thumbnail_original(&file, format, fingerprint),
            Err(DecodeError::Unsupported),
            "{name}"
        );
        assert_eq!(
            render_original(&file, format, fingerprint, DisplaySize::Preview),
            Err(DecodeError::Unsupported),
            "{name}"
        );
    }
}

#[test]
fn truncated_preview_is_not_used_and_never_panics() {
    let (small, large) = (jpeg(8, 4), jpeg(32, 16));
    let whole = raw(&small, Some(&large));
    let cut = &whole[..whole.len() - 4];
    // Le grand JPEG est coupé : la miniature complète reste utilisable.
    let file = open(&[("t.nef", cut)], "t.nef");
    let image = decode_original(&file, PhotoFormat::Nef).unwrap();
    assert_eq!(image.width(), 8);
    // Coupé avant toute déclaration d’aperçu : format indisponible.
    for len in [3, 12, 20] {
        let file = open(&[("t.nef", &whole[..len])], "t.nef");
        assert_eq!(
            decode_original(&file, PhotoFormat::Nef).unwrap_err(),
            DecodeError::Unsupported
        );
    }
}

#[test]
fn incomplete_tiff_preview_declaration_is_reported_at_each_entry_point() {
    let jpeg = jpeg(32, 16);
    let mut truncated = raw(&jpeg, None);
    truncated.truncate(40); // La valeur de JPEGInterchangeFormatLength manque.

    let offset_only = [(0x0201, 26)];
    let length_only = [(0x0202, jpeg.len() as u32)];
    for (name, entries) in [
        ("offset-only.nef", offset_only),
        ("length-only.nef", length_only),
    ] {
        let mut bytes = b"II*\0\x08\0\0\0".to_vec();
        bytes.extend(ifd(&entries, 0));
        bytes.extend(&jpeg);
        assert_invalid_preview(name, &bytes);
    }
    assert_invalid_preview("truncated-ifd.nef", &truncated);
}

fn assert_invalid_preview(name: &str, bytes: &[u8]) {
    let file = open(&[(name, bytes)], name);
    let fingerprint = ExactFingerprint {
        byte_size: bytes.len() as u64,
        blake3: *blake3::hash(bytes).as_bytes(),
    };
    assert_eq!(
        decode_original(&file, PhotoFormat::Nef).unwrap_err(),
        DecodeError::InvalidImage,
        "{name}"
    );
    assert_eq!(
        thumbnail_original(&file, PhotoFormat::Nef, fingerprint),
        Err(DecodeError::InvalidImage),
        "{name}"
    );
    assert_eq!(
        render_original(&file, PhotoFormat::Nef, fingerprint, DisplaySize::Preview),
        Err(DecodeError::InvalidImage),
        "{name}"
    );
}

#[test]
fn source_stays_byte_identical() {
    let bytes = raw(&jpeg(8, 4), Some(&jpeg(640, 320)));
    let dir = fixture(&[("r.nef", &bytes)]);
    let path = dir.join("r.nef");
    let before = fs::metadata(&path).unwrap().modified().unwrap();
    let permissions = fs::metadata(&path).unwrap().permissions();
    let file = SourceRef::from_path(path.clone()).unwrap();
    let fingerprint = ExactFingerprint {
        byte_size: bytes.len() as u64,
        blake3: *blake3::hash(&bytes).as_bytes(),
    };
    let thumbnail = thumbnail_original(&file, PhotoFormat::Nef, fingerprint).unwrap();
    let preview =
        render_original(&file, PhotoFormat::Nef, fingerprint, DisplaySize::Preview).unwrap();
    for (jpeg, expected) in [(thumbnail, (320, 160)), (preview, (640, 320))] {
        let image = image::load_from_memory_with_format(&jpeg, image::ImageFormat::Jpeg).unwrap();
        assert_eq!((image.width(), image.height()), expected);
    }
    let stale = ExactFingerprint {
        blake3: [0; 32],
        ..fingerprint
    };
    assert_eq!(
        thumbnail_original(&file, PhotoFormat::Nef, stale),
        Err(DecodeError::Read)
    );
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), before);
    assert_eq!(fs::metadata(&path).unwrap().permissions(), permissions);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
}

#[test]
fn incomplete_embedded_jpeg_is_reported_when_raw_decoding_is_unavailable() {
    let jpeg = jpeg(32, 16);
    let missing_eoi = raw(&jpeg[..jpeg.len() - 2], None);
    let mut truncated_container = raw(&jpeg, None);
    let preview_offset = truncated_container.len() - jpeg.len();
    truncated_container.truncate(truncated_container.len() - 2);
    for (name, bytes) in [
        ("missing-eoi.nef", missing_eoi.as_slice()),
        ("truncated-container.nef", truncated_container.as_slice()),
        (
            "before-preview.nef",
            &truncated_container[..preview_offset - 1],
        ),
        (
            "missing-preview.nef",
            &truncated_container[..preview_offset],
        ),
        (
            "partial-signature.nef",
            &truncated_container[..preview_offset + 1],
        ),
    ] {
        assert_invalid_preview(name, bytes);
    }
}
