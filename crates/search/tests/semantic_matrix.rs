use std::time::Instant;

use photo_finder_search::{ExactImageMatrix, VectorError, VectorGeneration};

const DIMENSION: usize = 768;

fn generation() -> VectorGeneration {
    VectorGeneration {
        model_id: "siglip2".into(),
        model_version: "75de2d55ec2d0b4efc50b3e9ad70dba96a7b2fa2".into(),
        // Nom de recette pour le contrat de prétraitement fixé avec cette révision SRC-002.
        preprocessing_version: "siglip2-224-fixture".into(),
        dimension: DIMENSION.try_into().unwrap(),
    }
}

fn unit(axis: usize, sign: f32) -> Vec<f32> {
    let mut vector = vec![0.0; DIMENSION];
    vector[axis] = sign;
    vector
}

fn dense(seed: usize) -> Vec<f32> {
    let mut vector: Vec<_> = (0..DIMENSION)
        .map(|column| ((column * (seed + 1) + 13 * seed) % 97) as f32 - 48.0)
        .collect();
    let norm = vector.iter().map(|value| value * value).sum::<f32>().sqrt();
    vector.iter_mut().for_each(|value| *value /= norm);
    vector
}

#[test]
fn exhaustive_reference_scores_and_filters() {
    let generation = generation();
    let query = dense(7);
    let corpus: Vec<_> = (0..41)
        .map(|id| (format!("photo-{id:02}"), dense(id)))
        .collect();
    let eligible = |id: &str| !id.ends_with('3') && id != "photo-07";
    let mut matrix = ExactImageMatrix::new(generation.clone());
    for (id, vector) in corpus.iter().rev() {
        matrix.upsert(id, &generation, vector).unwrap();
    }
    let mut reference: Vec<_> = corpus
        .iter()
        .filter(|(id, _)| eligible(id))
        .map(|(id, image)| {
            let mut product = 0.0;
            let mut image_norm = 0.0;
            let mut query_norm = 0.0;
            for (&left, &right) in image.iter().zip(&query) {
                let (left, right) = (f64::from(left), f64::from(right));
                product += left * right;
                image_norm += left * left;
                query_norm += right * right;
            }
            (id.as_str(), product / (image_norm * query_norm).sqrt())
        })
        .collect();
    reference.sort_by(|left, right| right.1.total_cmp(&left.1).then(left.0.cmp(right.0)));
    for limit in [0, 1, 10, usize::MAX] {
        let hits = matrix.search(&generation, &query, limit, eligible).unwrap();
        assert_eq!(hits.len(), limit.min(reference.len()));
        for (hit, &(id, score)) in hits.iter().zip(&reference) {
            assert_eq!(hit.photo_id, id);
            assert!((f64::from(hit.score) - score).abs() < 1e-6);
        }
    }
    assert!(matrix
        .search(&generation, &query, 10, |_| false)
        .unwrap()
        .is_empty());
}

#[test]
fn ties_updates_removals_and_rebuild() {
    let generation = generation();
    let query = unit(0, 1.0);
    let negative = unit(0, -1.0);
    let orthogonal = unit(1, 1.0);
    let mut matrix = ExactImageMatrix::new(generation.clone());
    let ranking = |matrix: &ExactImageMatrix, limit| {
        matrix
            .search(&generation, &query, limit, |_| true)
            .unwrap()
            .into_iter()
            .map(|hit| (hit.photo_id.to_owned(), hit.score))
            .collect::<Vec<_>>()
    };
    assert!(matrix.is_empty());
    for (id, vector) in [
        ("c", &query),
        ("b", &query),
        ("a", &query),
        ("d", &negative),
    ] {
        matrix.upsert(id, &generation, vector).unwrap();
    }
    assert_eq!(ranking(&matrix, 2), [("a".into(), 1.0), ("b".into(), 1.0)]);
    matrix.upsert("b", &generation, &negative).unwrap();
    matrix.upsert("b", &generation, &negative).unwrap();
    assert_eq!(matrix.len(), 4);
    assert!(matrix.remove("c")); // Déplace « d », dont la ligne doit rester modifiable.
    assert!(!matrix.remove("c"));
    matrix.upsert("d", &generation, &orthogonal).unwrap();

    let mut rebuilt = ExactImageMatrix::new(generation.clone());
    for (id, vector) in [("d", &orthogonal), ("b", &negative), ("a", &query)] {
        rebuilt.upsert(id, &generation, vector).unwrap();
    }
    assert_eq!(
        ranking(&matrix, 10),
        [("a".into(), 1.0), ("d".into(), 0.0), ("b".into(), -1.0)]
    );
    assert_eq!(ranking(&matrix, 10), ranking(&rebuilt, 10));
    assert!(matrix.remove("b"));
    matrix.upsert("c", &generation, &query).unwrap();
    assert_eq!(
        ranking(&matrix, 3),
        [("a".into(), 1.0), ("c".into(), 1.0), ("d".into(), 0.0)]
    );
}

#[test]
fn incompatible_generations_and_invalid_vectors_are_rejected() {
    let generation = generation();
    let mut matrix = ExactImageMatrix::new(generation.clone());
    let query = unit(0, 1.0);
    let orthogonal = unit(1, 1.0);
    matrix
        .upsert("compatible", &generation, &orthogonal)
        .unwrap();
    for incompatible in [
        VectorGeneration {
            model_id: "other".into(),
            ..generation.clone()
        },
        VectorGeneration {
            model_version: "old".into(),
            ..generation.clone()
        },
        VectorGeneration {
            preprocessing_version: "old".into(),
            ..generation.clone()
        },
        VectorGeneration {
            dimension: 256.try_into().unwrap(),
            ..generation.clone()
        },
    ] {
        for id in ["incompatible", "compatible"] {
            assert_eq!(
                matrix.upsert(id, &incompatible, &query),
                Err(VectorError::IncompatibleGeneration)
            );
        }
        assert_eq!(
            matrix.search(&incompatible, &query, 10, |_| true),
            Err(VectorError::IncompatibleGeneration)
        );
    }
    assert_eq!(
        matrix.upsert("compatible", &generation, &query[..1]),
        Err(VectorError::WrongDimension {
            expected: DIMENSION,
            actual: 1
        }),
    );
    for invalid in [
        unit(0, 0.0),
        unit(0, 2.0),
        unit(0, f32::NAN),
        unit(0, f32::INFINITY),
    ] {
        assert_eq!(
            matrix.upsert("compatible", &generation, &invalid),
            Err(VectorError::InvalidUnitVector)
        );
        assert_eq!(
            matrix.search(&generation, &invalid, 10, |_| true),
            Err(VectorError::InvalidUnitVector)
        );
    }
    let hits = matrix.search(&generation, &query, 10, |_| true).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!((hits[0].photo_id, hits[0].score), ("compatible", 0.0));
}

#[test]
#[ignore = "mesure CPU à lancer en release, matrice de 500 000 lignes en RAM"]
fn measure_synthetic_capacity() {
    let generation = generation();
    let corpus: Vec<_> = (0..97).map(dense).collect();
    for rows in [60_000, 500_000] {
        let start = Instant::now();
        let mut matrix = ExactImageMatrix::new(generation.clone());
        for row in 0..rows {
            matrix
                .upsert(
                    &format!("photo-{row:06}"),
                    &generation,
                    &corpus[row % corpus.len()],
                )
                .unwrap();
        }
        let build = start.elapsed();
        let _ = matrix
            .search(&generation, &corpus[0], 100, |_| true)
            .unwrap();
        let mut scans: Vec<_> = corpus[..20]
            .iter()
            .map(|query| {
                let start = Instant::now();
                let hits = matrix.search(&generation, query, 100, |_| true).unwrap();
                let elapsed = start.elapsed();
                assert_eq!(hits.len(), 100);
                elapsed
            })
            .collect();
        scans.sort_unstable();
        let payload = rows * DIMENSION * size_of::<f32>();
        println!(
            "{rows} lignes, {payload} octets FP32, reconstruction {build:?}, P95 (20 scans) {:?}",
            scans[18]
        );
    }
}
