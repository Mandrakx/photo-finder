use std::{fs, io, path::PathBuf};

use photo_finder_indexer::{process_in_batches, ResumePoint};
use rusqlite::Connection;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "photo-finder-idx013-batches-{}-{name}",
        std::process::id()
    ));
    fs::create_dir(&d).unwrap();
    d
}

#[test]
fn persisted_pause_finishes_current_batch_and_resumes_without_replay() {
    let d = dir("pause");
    // Simule la décision persistante de l'ordonnanceur, distincte du point de reprise.
    let pause = d.join("paused");
    let items: Vec<u32> = (0..10).collect(); // lots de 3 : 4 lots
    let mut seen: Vec<u32> = Vec::new();
    let mut reported = Vec::new();
    let mut report = |validated| {
        let persisted = ResumePoint::try_open(&d, "job")?;
        assert_eq!(persisted.next_batch(), validated);
        reported.push(persisted.validated_items(items.len(), 3)?);
        Ok(())
    };

    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    let n = point
        .process_batches_with_progress(
            &items,
            3,
            || pause.try_exists(),
            |batch| {
                if batch[0] == 3 {
                    fs::write(&pause, b"paused").unwrap();
                }
                seen.extend_from_slice(batch);
                Ok(())
            },
            &mut report,
        )
        .unwrap();
    assert_eq!(n, 2);
    assert_eq!(seen, vec![0, 1, 2, 3, 4, 5]);
    drop(point);

    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    assert_eq!(point.next_batch(), 2);
    assert_eq!(point.validated_items(items.len(), 3).unwrap(), 6);
    assert_eq!(
        point
            .process_batches_with_progress(
                &items,
                3,
                || pause.try_exists(),
                |_| panic!("Lot lancé en pause"),
                |_| panic!("Progression republiée en pause"),
            )
            .unwrap(),
        0
    );
    assert_eq!(ResumePoint::try_open(&d, "job").unwrap().next_batch(), 2);

    fs::remove_file(&pause).unwrap();
    let n = point
        .process_batches_with_progress(
            &items,
            3,
            || pause.try_exists(),
            |b| {
                assert!(b[0] >= 6, "lot rejoué : {b:?}");
                seen.extend_from_slice(b);
                Ok(())
            },
            &mut report,
        )
        .unwrap();
    assert_eq!(n, 2);
    assert_eq!(seen, items);
    assert_eq!(reported, [3, 6, 9, 10]);

    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    assert_eq!(point.next_batch(), 4);
    assert_eq!(
        process_in_batches(&items, 3, &mut point, || false, |_| panic!("Lot rejoué")).unwrap(),
        0
    );
}

#[test]
fn pause_before_first_batch_survives_reopen_without_checkpoint() {
    let profile = dir("pause-before-first-batch");
    let pause = profile.join("paused");
    fs::write(&pause, b"paused").unwrap();
    let items = [10, 20, 30];

    for _ in 0..2 {
        let mut point = ResumePoint::try_open(&profile, "import").unwrap();
        assert_eq!(
            point
                .process_batches_with_progress(
                    &items,
                    2,
                    || pause.try_exists(),
                    |_| panic!("Premier lot lancé en pause"),
                    |_| panic!("Progression publiée en pause"),
                )
                .unwrap(),
            0
        );
        assert!(point.validated_items(items.len(), 2).unwrap() < items.len());
        assert!(!profile.join("indexing-resume.json").exists());
    }

    fs::remove_file(pause).unwrap();
    let mut point = ResumePoint::try_open(&profile, "import").unwrap();
    let mut seen = Vec::new();
    assert_eq!(
        point
            .process_batches(
                &items,
                2,
                || Ok(false),
                |batch| {
                    seen.extend_from_slice(batch);
                    Ok(())
                }
            )
            .unwrap(),
        2
    );
    assert_eq!(seen, items);
    let mut point = ResumePoint::try_open(&profile, "import").unwrap();
    assert_eq!(point.validated_items(items.len(), 2).unwrap(), items.len());
    assert_eq!(
        point
            .process_batches(
                &items,
                2,
                || panic!("Arrêt consulté après le dernier lot"),
                |_| panic!("Lot validé rejoué"),
            )
            .unwrap(),
        0
    );
}

#[test]
fn empty_plan_is_finished_without_pause_check_or_progress_callback() {
    let profile = dir("empty-plan");
    let mut point = ResumePoint::try_open(&profile, "import").unwrap();
    assert_eq!(
        point
            .process_batches_with_progress(
                &[] as &[u32],
                2,
                || panic!("Arrêt consulté pour un plan vide"),
                |_| panic!("Lot lancé pour un plan vide"),
                |_| panic!("Notification pour un plan vide"),
            )
            .unwrap(),
        0
    );
    assert_eq!(point.validated_items(0, 2).unwrap(), 0);
    assert!(!profile.join("indexing-resume.json").exists());
}

#[test]
fn paused_import_keeps_its_checkpoint_while_another_import_completes() {
    let profile = dir("independent-imports");
    let first = profile.join("first-job");
    let second = profile.join("second-job");
    fs::create_dir(&first).unwrap();
    fs::create_dir(&second).unwrap();
    let pause = first.join("paused");
    let mut first_job = ResumePoint::try_open(&first, "first").unwrap();
    assert_eq!(
        first_job
            .process_batches(
                &[1, 2, 3],
                2,
                || pause.try_exists(),
                |batch| {
                    assert_eq!(batch, [1, 2]);
                    fs::write(&pause, b"paused")
                }
            )
            .unwrap(),
        1
    );
    drop(first_job);

    let mut second_job = ResumePoint::try_open(&second, "second").unwrap();
    assert_eq!(second_job.next_batch(), 0);
    assert_eq!(
        second_job
            .process_batches(
                &[4, 5],
                2,
                || Ok(false),
                |batch| {
                    assert_eq!(batch, [4, 5]);
                    Ok(())
                }
            )
            .unwrap(),
        1
    );
    drop(second_job);

    let mut first_job = ResumePoint::try_open(&first, "first").unwrap();
    assert_eq!(first_job.validated_items(3, 2).unwrap(), 2);
    assert_eq!(
        first_job
            .process_batches(
                &[1, 2, 3],
                2,
                || pause.try_exists(),
                |_| { panic!("Le premier import est toujours en pause") }
            )
            .unwrap(),
        0
    );
    fs::remove_file(&pause).unwrap();
    assert_eq!(
        first_job
            .process_batches_with_progress(
                &[1, 2, 3],
                2,
                || pause.try_exists(),
                |batch| {
                    assert_eq!(batch, [3]);
                    Ok(())
                },
                |validated| {
                    let reopened = ResumePoint::try_open(&first, "first")?;
                    assert_eq!(reopened.next_batch(), validated);
                    assert_eq!(reopened.validated_items(3, 2)?, 3);
                    Ok(())
                },
            )
            .unwrap(),
        1
    );
    let reopened = ResumePoint::try_open(&second, "second").unwrap();
    assert_eq!(reopened.validated_items(2, 2).unwrap(), 2);
}

#[test]
fn unavailable_pause_state_blocks_next_batch_until_reopened() {
    let d = dir("pause-read-error");
    let items = [0, 1, 2, 3, 4];
    let mut seen = Vec::new();
    {
        let mut point = ResumePoint::try_open(&d, "job").unwrap();
        let mut checks = 0;
        let error = point
            .process_batches(
                &items,
                2,
                || {
                    checks += 1;
                    if checks == 2 {
                        Err(io::Error::other("État de pause indisponible"))
                    } else {
                        Ok(false)
                    }
                },
                |batch| {
                    seen.extend_from_slice(batch);
                    Ok(())
                },
            )
            .unwrap_err();
        assert_eq!(error.to_string(), "État de pause indisponible");
        assert_eq!(checks, 2);
        assert_eq!(point.next_batch(), 1);
        assert_eq!(seen, [0, 1]);
    }

    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    assert_eq!(point.next_batch(), 1);
    assert_eq!(
        point
            .process_batches(
                &items,
                2,
                || Ok(false),
                |batch| {
                    seen.extend_from_slice(batch);
                    Ok(())
                },
            )
            .unwrap(),
        2
    );
    assert_eq!(seen, items);
    assert_eq!(ResumePoint::try_open(&d, "job").unwrap().next_batch(), 3);
}

#[test]
fn failed_progress_notification_preserves_checkpoint_and_skips_validated_batch() {
    let d = dir("progress-error");
    let items = [0, 1, 2, 3, 4];
    let mut processed = Vec::new();
    let mut reported = Vec::new();
    let mut point = ResumePoint::try_open(&d, "job").unwrap();

    let error = point
        .process_batches_with_progress(
            &items,
            2,
            || Ok(false),
            |batch| {
                processed.extend_from_slice(batch);
                Ok(())
            },
            |validated| {
                assert_eq!(ResumePoint::try_open(&d, "job")?.next_batch(), validated);
                reported.push(validated);
                Err(io::Error::other("Suivi indisponible"))
            },
        )
        .unwrap_err();
    assert_eq!(error.to_string(), "Suivi indisponible");
    assert_eq!(point.next_batch(), 1);
    assert_eq!(processed, [0, 1]);
    assert_eq!(reported, [1]);
    drop(point);

    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    assert_eq!(point.next_batch(), 1);
    assert_eq!(point.validated_items(items.len(), 2).unwrap(), 2);
    let count = point
        .process_batches_with_progress(
            &items,
            2,
            || Ok(false),
            |batch| {
                processed.extend_from_slice(batch);
                Ok(())
            },
            |validated| {
                assert_eq!(ResumePoint::try_open(&d, "job")?.next_batch(), validated);
                reported.push(validated);
                Ok(())
            },
        )
        .unwrap();
    assert_eq!(count, 2);
    assert_eq!(processed, items);
    assert_eq!(reported, [1, 2, 3]);
}

#[test]
fn terminal_progress_is_recoverable_after_notification_failure() {
    let d = dir("terminal-progress-error");
    let items = [0, 1, 2, 3, 4];
    let mut processed = Vec::new();
    {
        let mut point = ResumePoint::try_open(&d, "job").unwrap();
        let error = point
            .process_batches_with_progress(
                &items,
                2,
                || Ok(false),
                |batch| {
                    processed.extend_from_slice(batch);
                    Ok(())
                },
                |validated| {
                    if validated == 3 {
                        Err(io::Error::other("Suivi final indisponible"))
                    } else {
                        Ok(())
                    }
                },
            )
            .unwrap_err();
        assert_eq!(error.to_string(), "Suivi final indisponible");
    }

    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    assert_eq!(processed, items);
    assert_eq!(point.next_batch(), 3);
    assert_eq!(point.validated_items(items.len(), 2).unwrap(), items.len());
    assert_eq!(
        point
            .process_batches_with_progress(
                &items,
                2,
                || panic!("Arrêt consulté après le dernier lot"),
                |_| panic!("Lot validé rejoué"),
                |_| panic!("Notification dupliquée"),
            )
            .unwrap(),
        0
    );
}

#[test]
fn reopening_recovers_success_and_failure_counts_without_replaying_validated_items() {
    let profile = dir("reopen-outcomes");
    let db_path = profile.join("outcomes.sqlite");
    let items = [0, 1, 2, 3, 4];
    let mut attempts = Vec::new();
    let mut publish = |db: &mut Connection, batch: &[u32]| {
        let tx = db.transaction().unwrap();
        for &item in batch {
            attempts.push(item);
            tx.execute(
                "INSERT INTO outcomes (id, failed) VALUES (?1, ?2)",
                (item, item == 1 || item == 4),
            )
            .unwrap();
        }
        tx.commit().unwrap();
        Ok(())
    };
    let counts = |db: &Connection, covered: usize| -> (usize, usize) {
        db.query_row(
            "SELECT count(*) - coalesce(sum(failed), 0), coalesce(sum(failed), 0)
             FROM outcomes WHERE id < ?1",
            [covered],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap()
    };

    {
        let mut db = Connection::open(&db_path).unwrap();
        db.execute(
            "CREATE TABLE outcomes (id INTEGER PRIMARY KEY, failed INTEGER NOT NULL)",
            [],
        )
        .unwrap();
        let mut point = ResumePoint::try_open(&profile, "import").unwrap();
        let error = point
            .process_batches_with_progress(
                &items,
                2,
                || Ok(false),
                |batch| publish(&mut db, batch),
                |_| Err(io::Error::other("Instantané non publié")),
            )
            .unwrap_err();
        assert_eq!(error.to_string(), "Instantané non publié");
    }

    let mut db = Connection::open(&db_path).unwrap();
    let mut point = ResumePoint::try_open(&profile, "import").unwrap();
    assert_eq!(point.next_batch(), 1);
    let covered = point.validated_items(items.len(), 2).unwrap();
    assert_eq!(covered, 2);
    assert_eq!(counts(&db, covered), (1, 1));
    assert_eq!(
        point
            .process_batches(&items, 2, || Ok(false), |batch| publish(&mut db, batch))
            .unwrap(),
        2
    );
    assert_eq!(attempts, items);
    let point = ResumePoint::try_open(&profile, "import").unwrap();
    let covered = point.validated_items(items.len(), 2).unwrap();
    assert_eq!(covered, items.len());
    assert_eq!(counts(&db, covered), (3, 2));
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
fn reopening_rejects_changed_batch_layout_before_resuming_original_plan() {
    let d = dir("changed-layout");
    let items = [0, 1, 2, 3, 4];
    let mut attempted = Vec::new();
    {
        let mut point = ResumePoint::try_open(&d, "job").unwrap();
        let stop = std::cell::Cell::new(false);
        assert_eq!(
            point
                .process_batches(
                    &items,
                    3,
                    || Ok(stop.get()),
                    |batch| {
                        attempted.extend_from_slice(batch);
                        stop.set(true);
                        Ok(())
                    },
                )
                .unwrap(),
            1
        );
    }

    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    let checkpoint = d.join("indexing-resume.json");
    let persisted = fs::read(&checkpoint).unwrap();
    // Both changed plans still contain two lots, so a lot count check alone passes.
    for (plan, batch_size) in [(&items[..], 4), (&items[..4], 3)] {
        assert_eq!(
            point
                .validated_items(plan.len(), batch_size)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );
        let error = point
            .process_batches_with_progress(
                plan,
                batch_size,
                || panic!("Pause consultée avec un plan incompatible"),
                |_| panic!("Lot lancé avec un plan incompatible"),
                |_| panic!("Progression publiée avec un plan incompatible"),
            )
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(fs::read(&checkpoint).unwrap(), persisted);
    }

    assert_eq!(point.validated_items(items.len(), 3).unwrap(), 3);
    assert_eq!(
        point
            .process_batches(
                &items,
                3,
                || Ok(false),
                |batch| {
                    attempted.extend_from_slice(batch);
                    Ok(())
                },
            )
            .unwrap(),
        1
    );
    assert_eq!(attempted, items);
    let point = ResumePoint::try_open(&d, "job").unwrap();
    assert_eq!(point.validated_items(items.len(), 3).unwrap(), items.len());
}

#[test]
fn checkpoint_beyond_batch_count_rejects_shortened_plan() {
    let d = dir("shortened-plan");
    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    let items = [0, 1, 2, 3, 4];
    for index in 0..3 {
        point.commit(index).unwrap();
    }
    drop(point);

    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    let error = process_in_batches(
        &items[..4],
        2,
        &mut point,
        || panic!("Arrêt consulté avec un plan incompatible"),
        |_| panic!("Lot lancé avec un plan incompatible"),
    )
    .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    assert_eq!(point.next_batch(), 3);
    assert_eq!(ResumePoint::try_open(&d, "job").unwrap().next_batch(), 3);
}

fn publish_batch(db: &mut Connection, batch: &[u32]) {
    let tx = db.transaction().unwrap();
    for item in batch {
        tx.execute("INSERT OR IGNORE INTO published (id) VALUES (?1)", [item])
            .unwrap();
    }
    tx.commit().unwrap();
}

fn published_items(db: &Connection) -> Vec<u32> {
    db.prepare("SELECT id FROM published ORDER BY id")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn first_published_batch_without_checkpoint_is_retried_after_reopen() {
    let d = dir("first-checkpoint-error");
    let items = [10, 20, 30];
    let db_path = d.join("published.sqlite");
    let temporary = d.join("indexing-resume.json.tmp");
    let mut attempts = Vec::new();
    {
        let mut db = Connection::open(&db_path).unwrap();
        db.execute("CREATE TABLE published (id INTEGER PRIMARY KEY)", [])
            .unwrap();
        fs::create_dir(&temporary).unwrap();
        let mut point = ResumePoint::try_open(&d, "job").unwrap();
        assert!(point
            .process_batches_with_progress(
                &items,
                2,
                || Ok(false),
                |batch| {
                    attempts.push(batch[0]);
                    publish_batch(&mut db, batch);
                    Ok(())
                },
                |_| panic!("Notification avant le premier point de reprise"),
            )
            .is_err());
        assert_eq!(point.next_batch(), 0);
        assert!(!d.join("indexing-resume.json").exists());
    }

    let mut db = Connection::open(&db_path).unwrap();
    assert_eq!(published_items(&db), [10, 20]);
    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    assert_eq!(point.validated_items(items.len(), 2).unwrap(), 0);
    assert_eq!(attempts, [10]);
    fs::remove_dir(&temporary).unwrap();

    let mut notified = Vec::new();
    assert_eq!(
        point
            .process_batches_with_progress(
                &items,
                2,
                || Ok(false),
                |batch| {
                    attempts.push(batch[0]);
                    publish_batch(&mut db, batch);
                    Ok(())
                },
                |validated| {
                    let stored = ResumePoint::try_open(&d, "job")?;
                    assert_eq!(stored.next_batch(), validated);
                    notified.push(stored.validated_items(items.len(), 2)?);
                    Ok(())
                },
            )
            .unwrap(),
        2
    );
    assert_eq!(attempts, [10, 10, 30]);
    assert_eq!(notified, [2, 3]);
    assert_eq!(published_items(&db), items);
}

#[test]
fn interrupted_transaction_rolls_back_before_resume() {
    let d = dir("transaction-interrupted");
    let items = [0, 1, 2, 3, 4];
    let db_path = d.join("published.sqlite");
    let mut attempts = Vec::new();

    {
        let mut db = Connection::open(&db_path).unwrap();
        db.execute("CREATE TABLE published (id INTEGER PRIMARY KEY)", [])
            .unwrap();
        let mut point = ResumePoint::try_open(&d, "job").unwrap();
        let error = process_in_batches(
            &items,
            2,
            &mut point,
            || false,
            |batch| {
                attempts.push(batch[0]);
                let tx = db.transaction().unwrap();
                for item in batch {
                    tx.execute("INSERT INTO published (id) VALUES (?1)", [item])
                        .unwrap();
                    if *item == 2 {
                        return Err(io::ErrorKind::Interrupted.into());
                    }
                }
                tx.commit().unwrap();
                Ok(())
            },
        )
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::Interrupted);
        assert_eq!(attempts, [0, 2]);
        assert_eq!(point.next_batch(), 1);
    }

    let mut db = Connection::open(&db_path).unwrap();
    assert_eq!(published_items(&db), [0, 1]);
    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    assert_eq!(point.next_batch(), 1);
    assert_eq!(
        process_in_batches(
            &items,
            2,
            &mut point,
            || false,
            |batch| {
                attempts.push(batch[0]);
                let tx = db.transaction().unwrap();
                for item in batch {
                    tx.execute("INSERT INTO published (id) VALUES (?1)", [item])
                        .unwrap();
                }
                tx.commit().unwrap();
                Ok(())
            },
        )
        .unwrap(),
        2
    );
    assert_eq!(attempts, [0, 2, 2, 4]);
    assert_eq!(published_items(&db), items);
    assert_eq!(ResumePoint::try_open(&d, "job").unwrap().next_batch(), 3);
}

#[test]
fn published_batch_without_checkpoint_is_the_first_retried() {
    let d = dir("checkpoint-error");
    let items = [40, 10, 30, 20, 50];
    let temporary = d.join("indexing-resume.json.tmp");
    let db_path = d.join("published.sqlite");
    let mut db = Connection::open(&db_path).unwrap();
    db.execute("CREATE TABLE published (id INTEGER PRIMARY KEY)", [])
        .unwrap();
    let mut attempts = Vec::new();

    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    let mut reported = Vec::new();
    let result = point.process_batches_with_progress(
        &items,
        2,
        || Ok(false),
        |batch| {
            attempts.push(batch[0]);
            publish_batch(&mut db, batch);
            if batch[0] == 30 {
                fs::create_dir(&temporary).unwrap();
            }
            Ok(())
        },
        |validated| {
            reported.push(validated);
            Ok(())
        },
    );
    assert!(result.is_err());
    assert_eq!(attempts, [40, 30]);
    assert_eq!(reported, [1]);
    assert_eq!(point.next_batch(), 1);
    drop(point);
    drop(db);

    fs::remove_dir(&temporary).unwrap();
    let mut db = Connection::open(&db_path).unwrap();
    let published = published_items(&db);
    assert_eq!(published, [10, 20, 30, 40]);
    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    assert_eq!(point.next_batch(), 1);
    let covered = point.validated_items(items.len(), 2).unwrap();
    let recovered: Vec<_> = published
        .into_iter()
        .filter(|id| items[..covered].contains(id))
        .collect();
    assert_eq!(recovered, [10, 40]);

    assert_eq!(
        point
            .process_batches_with_progress(
                &items,
                2,
                || Ok(false),
                |batch| {
                    attempts.push(batch[0]);
                    publish_batch(&mut db, batch);
                    Ok(())
                },
                |validated| {
                    let persisted = ResumePoint::try_open(&d, "job")?;
                    assert_eq!(persisted.next_batch(), validated);
                    reported.push(validated);
                    Ok(())
                },
            )
            .unwrap(),
        2
    );
    assert_eq!(attempts, [40, 30, 30, 50]);
    assert_eq!(reported, [1, 2, 3]);
    assert_eq!(published_items(&db), [10, 20, 30, 40, 50]);
    assert_eq!(ResumePoint::try_open(&d, "job").unwrap().next_batch(), 3);
}
