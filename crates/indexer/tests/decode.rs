use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use image::codecs::{jpeg::JpegEncoder, png::PngEncoder, webp::WebPEncoder};
use image::{ExtendedColorType, ImageEncoder};
use photo_finder_indexer::decode::{
    decode_original, render_original, thumbnail_original, DecodeError, DisplaySize,
};
use photo_finder_indexer::{ExactFingerprint, PhotoFormat};
use source_access::{create_output, RootRegistry, SourceRef};

fn gray(x: u32, y: u32) -> u8 {
    match (x < 8, y < 4) {
        (true, true) => 25,
        (true, false) => 67,
        (false, true) => 128,
        (false, false) => 195,
    }
}

// Un motif asymétrique sur les deux axes.
fn samples() -> Vec<u8> {
    (0..128).map(|p| gray(p % 16, p / 16)).collect()
}

fn exif() -> Vec<u8> {
    b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0".to_vec()
}

fn jpeg() -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut bytes, 100);
    encoder.set_exif_metadata(exif()).unwrap();
    encoder
        .write_image(&samples(), 16, 8, ExtendedColorType::L8)
        .unwrap();
    bytes
}

fn png() -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = PngEncoder::new(&mut bytes);
    encoder.set_exif_metadata(exif()).unwrap();
    encoder
        .write_image(&samples(), 16, 8, ExtendedColorType::L8)
        .unwrap();
    bytes
}

fn webp() -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = WebPEncoder::new_lossless(&mut bytes);
    encoder.set_exif_metadata(exif()).unwrap();
    encoder
        .write_image(&samples(), 16, 8, ExtendedColorType::L8)
        .unwrap();
    bytes
}

fn tiff(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"II*\0\x08\0\0\0".to_vec();
    // Little-endian IFD, une bande brute, pixels gris, rotation horaire.
    let fields = [
        (256u16, 4u16, width),
        (257, 4, height),
        (258, 3, 8),
        (259, 3, 1),
        (262, 3, 1),
        (273, 4, 8 + 2 + 10 * 12 + 4),
        (274, 3, 6),
        (277, 3, 1),
        (278, 4, height),
        (279, 4, 128),
    ];
    bytes.extend((fields.len() as u16).to_le_bytes());
    for (tag, kind, value) in fields {
        bytes.extend(tag.to_le_bytes());
        bytes.extend(kind.to_le_bytes());
        bytes.extend(1u32.to_le_bytes());
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(0u32.to_le_bytes());
    bytes.extend(samples());
    bytes
}

fn fixture(files: &[(&str, &[u8])]) -> PathBuf {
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
    let source = target.join(format!("idx-006-{}-{nonce}", std::process::id()));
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

#[test]
fn renders_oriented_pixels_and_continues_after_truncation() {
    let jpeg = jpeg();
    let png = png();
    let webp = webp();
    let tiff = tiff(16, 8);
    let files = [
        ("valide.jpg", jpeg.as_slice(), PhotoFormat::Jpeg),
        ("tronque.jpg", &jpeg[..jpeg.len() - 2], PhotoFormat::Jpeg),
        ("valide.png", png.as_slice(), PhotoFormat::Png),
        ("valide.webp", webp.as_slice(), PhotoFormat::Webp),
        ("valide.tif", tiff.as_slice(), PhotoFormat::Tiff),
    ];
    let source = fixture(&files.map(|(name, bytes, _)| (name, bytes)));
    for (name, bytes, format) in files {
        let path = source.join(name);
        let before = path.metadata().unwrap();
        let image = decode_original(&SourceRef::from_path(path.clone()).unwrap(), format);
        if name == "tronque.jpg" {
            assert_eq!(image.unwrap_err(), DecodeError::InvalidImage);
        } else {
            let pixels = image.unwrap().to_luma8();
            assert_eq!(pixels.dimensions(), (8, 16), "{name}");
            for (x, y, pixel) in pixels.enumerate_pixels() {
                let expected = gray(y, 7 - x);
                assert!(pixel[0].abs_diff(expected) <= 1, "{name}");
            }
        }
        let after = path.metadata().unwrap();
        assert_eq!(before.modified().unwrap(), after.modified().unwrap());
        assert_eq!(before.permissions(), after.permissions());
        assert_eq!(bytes, fs::read(&path).unwrap());
    }
    assert_eq!(fs::read_dir(source).unwrap().count(), files.len());
}

#[test]
fn refuses_large_dimensions_and_large_pixel_buffers_before_decoding() {
    let dimension = tiff(32769, 1);
    let allocation = tiff(32768, 32768);
    let source = fixture(&[
        ("dimension.tif", &dimension),
        ("allocation.tif", &allocation),
    ]);
    for name in ["dimension.tif", "allocation.tif"] {
        let reference = SourceRef::from_path(source.join(name)).unwrap();
        assert_eq!(
            decode_original(&reference, PhotoFormat::Tiff).unwrap_err(),
            DecodeError::LimitExceeded
        );
    }
}

#[test]
fn gallery_and_viewer_render_oriented_jpegs_at_their_respective_bounds() {
    // Une large image verticale après rotation EXIF.
    let mut bytes = Vec::new();
    let mut encoder = PngEncoder::new(&mut bytes);
    encoder.set_exif_metadata(exif()).unwrap();
    encoder
        .write_image(&vec![128; 2000 * 1000], 2000, 1000, ExtendedColorType::L8)
        .unwrap();
    let source = fixture(&[("panorama.png", &bytes)]);
    let source_ref = SourceRef::from_path(source.join("panorama.png")).unwrap();
    let fingerprint = ExactFingerprint {
        byte_size: bytes.len() as u64,
        blake3: *blake3::hash(&bytes).as_bytes(),
    };
    let wrong_size = ExactFingerprint {
        byte_size: fingerprint.byte_size - 1,
        ..fingerprint
    };
    assert_eq!(
        thumbnail_original(&source_ref, PhotoFormat::Png, wrong_size),
        Err(DecodeError::Read)
    );
    let jpeg = thumbnail_original(&source_ref, PhotoFormat::Png, fingerprint).unwrap();
    let image = image::load_from_memory_with_format(&jpeg, image::ImageFormat::Jpeg).unwrap();
    assert_eq!((image.width(), image.height()), (160, 320));
    let preview = render_original(
        &source_ref,
        PhotoFormat::Png,
        fingerprint,
        DisplaySize::Preview,
    )
    .unwrap();
    let image = image::load_from_memory_with_format(&preview, image::ImageFormat::Jpeg).unwrap();
    assert_eq!((image.width(), image.height()), (800, 1600));
    // Même taille, autre contenu, y compris si un seul octet final diffère.
    let mut substituted = bytes.clone();
    *substituted.last_mut().unwrap() ^= 1;
    let wrong = ExactFingerprint {
        blake3: *blake3::hash(&substituted).as_bytes(),
        ..fingerprint
    };
    assert_eq!(
        thumbnail_original(&source_ref, PhotoFormat::Png, wrong),
        Err(DecodeError::Read)
    );
    assert_eq!(fs::read(source.join("panorama.png")).unwrap(), bytes);
    assert_eq!(fs::read_dir(source).unwrap().count(), 1);
}

#[test]
fn heic_rejects_invalid_input_and_a_stale_revision() {
    let source = fixture(&[("bad.heic", b"not an image")]);
    let file = SourceRef::from_path(source.join("bad.heic")).unwrap();
    assert_eq!(
        decode_original(&file, PhotoFormat::Heic).unwrap_err(),
        DecodeError::InvalidImage
    );
    let stale = ExactFingerprint {
        byte_size: 12,
        blake3: [0; 32],
    };
    assert_eq!(
        thumbnail_original(&file, PhotoFormat::Heic, stale),
        Err(DecodeError::Read)
    );
}

#[test]
#[ignore = "Windows avec libheif et HEVC installés"]
fn heic_primary_image_and_both_jpeg_sizes() {
    // Mire synthétique 96 × 64 à deux plages, encodée par libheif 1.19.8.
    let bytes = include_bytes!("blocks.heic");
    let source = fixture(&[("blocks.heic", bytes)]);
    let file = SourceRef::from_path(source.join("blocks.heic")).unwrap();
    let fp = ExactFingerprint {
        byte_size: bytes.len() as u64,
        blake3: *blake3::hash(bytes).as_bytes(),
    };
    for size in [DisplaySize::Thumbnail, DisplaySize::Preview] {
        let data = render_original(&file, PhotoFormat::Heic, fp, size).unwrap();
        let image = image::load_from_memory(&data).unwrap().to_rgb8();
        assert_eq!(image.dimensions(), (96, 64));
        assert!(image.get_pixel(10, 32)[0] > 200);
        assert!(image.get_pixel(84, 32)[1] > 200);
    }
    assert_eq!(fs::read(source.join("blocks.heic")).unwrap(), bytes);
}
