use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use image::codecs::{jpeg::JpegEncoder, png::PngEncoder};
use image::imageops::{resize, FilterType};
use image::{DynamicImage, ExtendedColorType, GrayImage, ImageEncoder, ImageFormat, Luma};
use photo_finder_indexer::decode::DecodeError;
use photo_finder_indexer::phash::{
    dhash, hamming_distance, PerceptualHash, CANDIDATE_MAX_DISTANCE,
};
use photo_finder_indexer::PhotoFormat;
use source_access::SourceRef;

// Dégradés et blocs déterministes, sans aléa.
fn scene(seed: u32) -> DynamicImage {
    DynamicImage::ImageLuma8(GrayImage::from_fn(256, 192, |x, y| {
        let v = match seed {
            0 => (x * 255 / 255) as u8 / 2 + if (x / 40 + y / 30) % 2 == 0 { 100 } else { 0 },
            _ => {
                (y * 255 / 191) as u8 / 2
                    + if ((x * 7 + y * 3) / 50) % 3 == 0 {
                        120
                    } else {
                        20
                    }
            }
        };
        Luma([v])
    }))
}

fn jpeg(image: &DynamicImage, quality: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut bytes, quality)
        .encode_image(&image.to_rgb8())
        .unwrap();
    bytes
}

fn png_with_orientation(image: &DynamicImage, orientation: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = PngEncoder::new(&mut bytes);
    // IFD TIFF little-endian avec un seul champ Orientation (0x0112).
    let mut exif = *b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x01\0\0\0\0\0\0\0";
    exif[18] = orientation;
    encoder.set_exif_metadata(exif.to_vec()).unwrap();
    encoder
        .write_image(
            image.as_luma8().unwrap().as_raw(),
            image.width(),
            image.height(),
            ExtendedColorType::L8,
        )
        .unwrap();
    bytes
}

#[test]
fn identical_images_have_distance_zero() {
    assert_eq!(hamming_distance(dhash(&scene(0)), dhash(&scene(0))), 0);
}

#[test]
fn resized_and_jpeg_copies_stay_within_threshold() {
    let original = scene(0);
    let half =
        DynamicImage::ImageLuma8(resize(&original.to_luma8(), 128, 96, FilterType::Triangle));
    for (variant, copy) in [("moitié et JPEG 70", &half), ("JPEG 70", &original)] {
        let decoded =
            image::load_from_memory_with_format(&jpeg(copy, 70), ImageFormat::Jpeg).unwrap();
        let distance = hamming_distance(dhash(&original), dhash(&decoded));
        assert!(
            distance <= CANDIDATE_MAX_DISTANCE,
            "{variant} : distance {distance}"
        );
    }
    let distance = hamming_distance(dhash(&original), dhash(&half));
    assert!(
        distance <= CANDIDATE_MAX_DISTANCE,
        "moitié : distance {distance}"
    );
}

#[test]
fn unrelated_image_is_far() {
    let distance = hamming_distance(dhash(&scene(0)), dhash(&scene(1)));
    assert!(distance > CANDIDATE_MAX_DISTANCE, "distance {distance}");
}

#[test]
fn decode_failure_is_not_absence() {
    let image = scene(0);
    let failed = PerceptualHash::from_decode(Some(Err(DecodeError::InvalidImage)));
    let absent = PerceptualHash::from_decode(None);
    assert_eq!(
        failed,
        PerceptualHash::DecodeFailed(DecodeError::InvalidImage)
    );
    assert_eq!(absent, PerceptualHash::Absent);
    assert_ne!(failed, absent);
    assert_eq!(
        PerceptualHash::from_decode(Some(Ok(&image))),
        PerceptualHash::Computed(dhash(&image))
    );
}

#[test]
fn hashes_display_orientation_and_reports_truncated_jpeg() {
    let reference = scene(0);
    let rotated = reference.rotate270();
    let mirrored = reference.fliph();
    let expected = dhash(&reference);
    assert_ne!(dhash(&rotated), expected);
    assert_ne!(dhash(&mirrored), expected);

    let mut truncated = jpeg(&reference, 70);
    truncated.truncate(truncated.len() - 2);
    let files = [
        (
            "tronque.jpg",
            truncated,
            PhotoFormat::Jpeg,
            PerceptualHash::DecodeFailed(DecodeError::InvalidImage),
        ),
        (
            "reference.png",
            png_with_orientation(&reference, 1),
            PhotoFormat::Png,
            PerceptualHash::Computed(expected),
        ),
        (
            "rotation.png",
            png_with_orientation(&rotated, 6),
            PhotoFormat::Png,
            PerceptualHash::Computed(expected),
        ),
        (
            "miroir.png",
            png_with_orientation(&mirrored, 2),
            PhotoFormat::Png,
            PerceptualHash::Computed(expected),
        ),
    ];

    // Profil de recette local. Les fichiers sont générés avant de servir de sources.
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let profile = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("u11.23")
        .join(format!("{}-{nonce}", std::process::id()));
    fs::create_dir_all(&profile).unwrap();
    for (name, bytes, _, _) in &files {
        fs::write(profile.join(name), bytes).unwrap();
    }

    for (name, bytes, format, expected) in &files {
        let path = profile.join(name);
        let before = fs::metadata(&path).unwrap();
        let source = SourceRef::from_path(path.clone()).unwrap();
        let actual = PerceptualHash::from_original(&source, *format);
        assert_eq!(actual, *expected, "{name}");
        assert_ne!(actual, PerceptualHash::Absent, "{name}");
        let after = fs::metadata(&path).unwrap();
        assert_eq!(fs::read(path).unwrap(), bytes.as_slice(), "{name}");
        assert_eq!(after.len(), before.len(), "{name}");
        assert_eq!(
            after.modified().unwrap(),
            before.modified().unwrap(),
            "{name}"
        );
        assert_eq!(after.permissions(), before.permissions(), "{name}");
    }
    assert_eq!(fs::read_dir(profile).unwrap().count(), files.len());
}
