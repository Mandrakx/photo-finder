use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use image::codecs::{jpeg::JpegEncoder, png::PngEncoder};
use image::imageops::{resize, FilterType};
use image::{DynamicImage, ExtendedColorType, GrayImage, ImageEncoder, ImageFormat, Luma};
use photo_finder_catalog::{DerivedDatabase, RebuildOutcome};
use photo_finder_indexer::decode::DecodeError;
use photo_finder_indexer::phash::{
    dhash, hamming_distance, PerceptualHash, CANDIDATE_MAX_DISTANCE, DHASH_ALGORITHM_VERSION,
};
use photo_finder_indexer::PhotoFormat;
use rusqlite::{Connection, OpenFlags, OptionalExtension};
use source_access::{RootRegistry, SourceRef};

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

fn jpeg(image: &DynamicImage, quality: u8, orientation: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut bytes, quality);
    encoder
        .set_exif_metadata(exif_orientation(orientation))
        .unwrap();
    encoder.encode_image(&image.to_rgb8()).unwrap();
    bytes
}

fn exif_orientation(orientation: u8) -> Vec<u8> {
    // IFD TIFF little-endian avec un seul champ Orientation (0x0112).
    let mut exif = *b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x01\0\0\0\0\0\0\0";
    exif[18] = orientation;
    exif.to_vec()
}

fn png_with_orientation(image: &DynamicImage, orientation: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = PngEncoder::new(&mut bytes);
    encoder
        .set_exif_metadata(exif_orientation(orientation))
        .unwrap();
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

fn recipe_profile() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let profile = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("u11.23")
        .join(format!("{}-{nonce}", std::process::id()));
    fs::create_dir_all(&profile).unwrap();
    profile
}

fn hash_source(directory: &Path, name: &str, format: PhotoFormat) -> PerceptualHash {
    let source = SourceRef::from_path(directory.join(name)).unwrap();
    PerceptualHash::from_original(&source, format)
}

#[test]
fn identical_images_have_distance_zero() {
    assert_eq!(hamming_distance(dhash(&scene(0)), dhash(&scene(0))), 0);
}

#[test]
fn fingerprint_bytes_follow_display_row_order() {
    let rows = [0x81u8, 0x42, 0x24, 0x18, 0x00, 0xff, 0x56, 0xa9];
    let image = DynamicImage::ImageLuma8(GrayImage::from_fn(9, 8, |x, y| {
        let increases = (u16::from(rows[y as usize]) >> (8 - x)).count_ones();
        Luma([increases as u8])
    }));

    assert_eq!(
        PerceptualHash::from_decode(Some(Ok(&image))).fingerprint_bytes(),
        Some(rows)
    );
}

#[test]
fn resized_and_jpeg_copies_stay_within_threshold() {
    let reference = jpeg(&scene(0), 95, 1);
    let decoded = image::load_from_memory_with_format(&reference, ImageFormat::Jpeg).unwrap();
    let half = DynamicImage::ImageLuma8(resize(&decoded.to_luma8(), 128, 96, FilterType::Triangle));
    let variants = [
        ("reference.jpg", reference, PhotoFormat::Jpeg),
        ("recompresse.jpg", jpeg(&decoded, 70, 1), PhotoFormat::Jpeg),
        (
            "moitie.png",
            png_with_orientation(&half, 1),
            PhotoFormat::Png,
        ),
        (
            "moitie-recompressee.jpg",
            jpeg(&half, 70, 1),
            PhotoFormat::Jpeg,
        ),
        (
            "moitie-recompressee-orientee.jpg",
            jpeg(&half.rotate270(), 70, 6),
            PhotoFormat::Jpeg,
        ),
    ];
    let profile = recipe_profile();
    for (name, bytes, _) in &variants {
        fs::write(profile.join(name), bytes).unwrap();
    }

    let PerceptualHash::Computed(reference) = hash_source(&profile, variants[0].0, variants[0].2)
    else {
        panic!("empreinte de référence indisponible");
    };
    for (name, _, format) in &variants[1..] {
        let actual = hash_source(&profile, name, *format);
        let PerceptualHash::Computed(hash) = actual else {
            panic!("{name} : {actual:?}");
        };
        let distance = hamming_distance(reference, hash);
        eprintln!("{name} : distance de Hamming {distance}");
        assert!(
            distance <= CANDIDATE_MAX_DISTANCE,
            "{name} : distance {distance}"
        );
    }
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
    assert_eq!(failed.fingerprint_bytes(), None);
    assert_eq!(absent.fingerprint_bytes(), None);
    assert_eq!(
        PerceptualHash::from_decode(Some(Ok(&image))),
        PerceptualHash::Computed(dhash(&image))
    );
    let flat = DynamicImage::ImageLuma8(GrayImage::from_pixel(32, 32, Luma([128])));
    assert_eq!(
        PerceptualHash::from_decode(Some(Ok(&flat))),
        PerceptualHash::Computed(0)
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

    let mut truncated = jpeg(&reference, 70, 1);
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
    let profile = recipe_profile();
    for (name, bytes, _, _) in &files {
        fs::write(profile.join(name), bytes).unwrap();
    }

    for (name, bytes, format, expected) in &files {
        let path = profile.join(name);
        let before = fs::metadata(&path).unwrap();
        let actual = hash_source(&profile, name, *format);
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

#[test]
fn derived_storage_rebuilds_computed_hashes_and_has_no_row_for_other_states() {
    let fixtures = recipe_profile();
    let scene = scene(0);
    let flat = DynamicImage::ImageLuma8(GrayImage::from_pixel(32, 32, Luma([128])));
    let samples = [
        (
            "scene.png",
            png_with_orientation(&scene.rotate270(), 6),
            PerceptualHash::Computed(dhash(&scene)),
        ),
        (
            "uniforme.png",
            png_with_orientation(&flat, 1),
            PerceptualHash::Computed(0),
        ),
        (
            "invalide.png",
            b"PNG invalide".to_vec(),
            PerceptualHash::DecodeFailed(DecodeError::InvalidImage),
        ),
        (
            "differe.png",
            png_with_orientation(&scene, 1),
            PerceptualHash::Absent,
        ),
    ];
    for (name, bytes, _) in &samples {
        fs::write(fixtures.join(name), bytes).unwrap();
    }
    let content_ids = samples.each_ref().map(|(_, bytes, _)| {
        // Identifiant stable de recette, indépendant du nom du fichier.
        blake3::hash(bytes).to_hex().to_string()
    });
    let source_metadata = samples
        .each_ref()
        .map(|(name, _, _)| fs::metadata(fixtures.join(name)).unwrap());

    let database = DerivedDatabase::PerceptualHashes;
    let version = DHASH_ALGORITHM_VERSION;
    let other_version = "dhash64-u11.23-temoin";
    let other_bytes = [0xA5; 8];
    let profile = recipe_profile();
    let registry = RootRegistry::new(&[&profile], &[&fixtures]).unwrap();
    let root = registry.application_root(&profile).unwrap();
    let database_path = profile.join(database.file_name());

    for pass in 0..2 {
        if pass == 1 {
            // Seul le fichier dérivé créé par cette recette est supprimé.
            fs::remove_file(&database_path).unwrap();
        }
        assert_eq!(
            database
                .rebuild_missing(&root, |rows| {
                    for ((name, _, expected), content_id) in samples.iter().zip(&content_ids) {
                        let actual = if *expected == PerceptualHash::Absent {
                            PerceptualHash::from_decode(None)
                        } else {
                            hash_source(&fixtures, name, PhotoFormat::Png)
                        };
                        assert_eq!(actual, *expected, "{name}");
                        if let Some(bytes) = actual.fingerprint_bytes() {
                            rows.insert_fingerprint(content_id, version, &bytes)?;
                            rows.insert_fingerprint(content_id, other_version, &other_bytes)?;
                        }
                    }
                    Ok(())
                })
                .unwrap(),
            RebuildOutcome::Published
        );
        assert_eq!(
            database
                .rebuild_missing(&root, |_| panic!("le fichier dérivé existe déjà"))
                .unwrap(),
            RebuildOutcome::AlreadyAvailable
        );

        let mut reader =
            Connection::open_with_flags(&database_path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        let snapshot = database.read_snapshot(&mut reader).unwrap();
        let mut lookup = snapshot
            .prepare(
                "SELECT fingerprint FROM perceptual_hashes
                     WHERE content_id = ?1 AND algorithm_version = ?2",
            )
            .unwrap();
        for ((name, _, expected), content_id) in samples.iter().zip(&content_ids) {
            // Le schéma actuel ne stocke que les empreintes calculées.
            let (current, other) = match expected {
                PerceptualHash::Computed(hash) => (Some(hash.to_be_bytes()), Some(other_bytes)),
                PerceptualHash::DecodeFailed(_) | PerceptualHash::Absent => (None, None),
            };
            for (version, expected_bytes) in [(version, current), (other_version, other)] {
                let stored: Option<Vec<u8>> = lookup
                    .query_row([content_id.as_str(), version], |row| row.get(0))
                    .optional()
                    .unwrap();
                assert_eq!(
                    stored.as_deref(),
                    expected_bytes.as_ref().map(|bytes| bytes.as_slice()),
                    "{name}, version {version}, passage {pass}"
                );
            }
        }
    }

    for ((name, bytes, _), before) in samples.iter().zip(source_metadata) {
        let path = fixtures.join(name);
        let after = fs::metadata(&path).unwrap();
        assert_eq!(fs::read(path).unwrap(), *bytes, "{name}");
        assert_eq!(after.len(), before.len(), "{name}");
        assert_eq!(
            after.modified().unwrap(),
            before.modified().unwrap(),
            "{name}"
        );
        assert_eq!(after.permissions(), before.permissions(), "{name}");
    }
    assert_eq!(fs::read_dir(fixtures).unwrap().count(), samples.len());
}
