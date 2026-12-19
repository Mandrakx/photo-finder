use std::{cell::Cell, collections::BTreeSet};
use std::{fs, io, path::PathBuf};

use photo_finder_indexer::{process_in_batches, ResumePoint};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "photo-finder-idx013-batches-{}-{name}",
        std::process::id()
    ));
    fs::create_dir(&d).unwrap();
    d
}

#[test]
fn pause_finishes_current_batch_and_resumes_without_replay() {
    let d = dir("pause");
    let items: Vec<u32> = (0..10).collect(); // lots de 3 : 4 lots
    let mut seen: Vec<u32> = Vec::new();

    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    let paused = Cell::new(false);
    let n = process_in_batches(
        &items,
        3,
        &mut point,
        || paused.get(),
        |batch| {
            if batch[0] == 3 {
                paused.set(true);
            }
            seen.extend_from_slice(batch);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(n, 2);
    assert_eq!(seen, vec![0, 1, 2, 3, 4, 5]);

    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    assert_eq!(point.next_batch(), 2);
    assert_eq!(
        process_in_batches(
            &items,
            3,
            &mut point,
            || true,
            |_| panic!("Lot lancé en pause")
        )
        .unwrap(),
        0
    );
    assert_eq!(ResumePoint::try_open(&d, "job").unwrap().next_batch(), 2);

    paused.set(false);
    let n = process_in_batches(
        &items,
        3,
        &mut point,
        || paused.get(),
        |b| {
            assert!(b[0] >= 6, "lot rejoué : {b:?}");
            seen.extend_from_slice(b);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(n, 2);
    assert_eq!(seen, items);

    let mut point = ResumePoint::open(&d, "job");
    assert_eq!(point.next_batch(), 4);
    assert_eq!(
        process_in_batches(&items, 3, &mut point, || false, |_| panic!("Lot rejoué")).unwrap(),
        0
    );
}

#[test]
fn failed_batch_is_retried_without_replaying_the_previous_batch() {
    let d = dir("process-error");
    let items = [0, 1, 2, 3, 4];
    let mut seen = Vec::new();
    let mut point = ResumePoint::open(&d, "job");
    let error = process_in_batches(
        &items,
        2,
        &mut point,
        || false,
        |batch| {
            if batch[0] == 2 {
                return Err(io::ErrorKind::Interrupted.into());
            }
            seen.extend_from_slice(batch);
            Ok(())
        },
    )
    .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::Interrupted);
    assert_eq!(seen, [0, 1]);
    assert_eq!(point.next_batch(), 1);

    let mut point = ResumePoint::open(&d, "job");
    assert_eq!(point.next_batch(), 1);
    let n = process_in_batches(
        &items,
        2,
        &mut point,
        || false,
        |batch| {
            seen.extend_from_slice(batch);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(n, 2);
    assert_eq!(seen, items);
}

#[test]
fn published_batch_without_checkpoint_is_the_first_retried() {
    let d = dir("checkpoint-error");
    let items = [0, 1, 2, 3, 4];
    let temporary = d.join("indexing-resume.json.tmp");
    let mut attempts = Vec::new();
    let mut published = BTreeSet::new();

    let mut point = ResumePoint::open(&d, "job");
    let result = process_in_batches(
        &items,
        2,
        &mut point,
        || false,
        |batch| {
            attempts.push(batch[0]);
            published.extend(batch.iter().copied());
            if batch[0] == 2 {
                fs::create_dir(&temporary).unwrap();
            }
            Ok(())
        },
    );
    assert!(result.is_err());
    assert_eq!(attempts, [0, 2]);
    assert_eq!(published.iter().copied().collect::<Vec<_>>(), [0, 1, 2, 3]);
    assert_eq!(point.next_batch(), 1);

    fs::remove_dir(&temporary).unwrap();
    let mut point = ResumePoint::open(&d, "job");
    assert_eq!(point.next_batch(), 1);
    assert_eq!(
        process_in_batches(
            &items,
            2,
            &mut point,
            || false,
            |batch| {
                attempts.push(batch[0]);
                published.extend(batch.iter().copied());
                Ok(())
            },
        )
        .unwrap(),
        2
    );
    assert_eq!(attempts, [0, 2, 2, 4]);
    assert_eq!(published.into_iter().collect::<Vec<_>>(), items);
    assert_eq!(ResumePoint::open(&d, "job").next_batch(), 3);
}
