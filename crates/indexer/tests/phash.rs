use image::codecs::jpeg::JpegEncoder;
use image::imageops::{resize, FilterType};
use image::{DynamicImage, GrayImage, ImageFormat, Luma};
use photo_finder_indexer::decode::DecodeError;
use photo_finder_indexer::phash::{
    dhash, hamming_distance, PerceptualHash, CANDIDATE_MAX_DISTANCE,
};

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

fn recompress(image: &DynamicImage, quality: u8) -> DynamicImage {
    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut bytes, quality)
        .encode_image(&image.to_rgb8())
        .unwrap();
    image::load_from_memory_with_format(&bytes, ImageFormat::Jpeg).unwrap()
}

#[test]
fn identical_images_have_distance_zero() {
    assert_eq!(hamming_distance(dhash(&scene(0)), dhash(&scene(0))), 0);
}

#[test]
fn resized_and_recompressed_copy_stays_below_threshold() {
    let original = scene(0);
    let half =
        DynamicImage::ImageLuma8(resize(&original.to_luma8(), 128, 96, FilterType::Triangle));
    let copy = recompress(&half, 70);
    let distance = hamming_distance(dhash(&original), dhash(&copy));
    assert!(distance <= CANDIDATE_MAX_DISTANCE, "distance {distance}");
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
