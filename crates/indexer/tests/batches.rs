use std::cell::Cell;
use std::fs;

use photo_finder_indexer::{process_in_batches, ResumePoint};

#[test]
fn stop_at_batch_k_then_resume_without_replay_or_duplicates() {
    let d = std::env::temp_dir().join(format!(
        "photo-finder-idx013-batches-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    let items: Vec<u32> = (0..10).collect(); // lots de 3 : 4 lots
    let mut seen: Vec<u32> = Vec::new();

    let mut point = ResumePoint::open(&d, "job");
    let calls = Cell::new(0);
    let n = process_in_batches(
        &items,
        3,
        &mut point,
        || {
            calls.set(calls.get() + 1);
            calls.get() > 2 // arrêt avant le lot 3 (k = 2 lots validés)
        },
        |b| {
            seen.extend_from_slice(b);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(n, 2);
    assert_eq!(seen, vec![0, 1, 2, 3, 4, 5]);

    // Redémarrage : nouveau ResumePoint relu depuis le disque.
    let mut point = ResumePoint::open(&d, "job");
    let n = process_in_batches(
        &items,
        3,
        &mut point,
        || false,
        |b| {
            assert!(b[0] >= 6, "lot rejoué : {b:?}");
            seen.extend_from_slice(b);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(n, 2);
    assert_eq!(seen, items);
}
