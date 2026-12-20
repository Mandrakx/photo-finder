use std::{fs, io, path::PathBuf};

use photo_finder_indexer::ResumePoint;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("photo-finder-idx013-{}-{name}", std::process::id()));
    fs::create_dir(&d).unwrap();
    d
}

fn run(dir: &std::path::Path, stop_after: usize) -> Vec<usize> {
    let mut point = ResumePoint::try_open(dir, "job").unwrap();
    let mut done = Vec::new();
    for (index, _) in point.pending(vec!["a"; 6]).collect::<Vec<_>>() {
        if done.len() == stop_after {
            break; // pause
        }
        point.commit(index).unwrap();
        done.push(index);
    }
    done
}

#[test]
fn resume_does_not_replay_validated_batches() {
    let d = dir("replay");
    assert_eq!(run(&d, 3), vec![0, 1, 2]);
    assert_eq!(run(&d, 10), vec![3, 4, 5]);
    assert!(run(&d, 10).is_empty());
}

#[test]
fn no_point_starts_from_zero() {
    let d = dir("none");
    assert_eq!(ResumePoint::try_open(&d, "job").unwrap().next_batch(), 0);
}

#[test]
fn validated_items_checks_plan_bounds_and_caps_partial_batch() {
    let d = dir("validated-items");
    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    assert_eq!(point.validated_items(0, 2).unwrap(), 0);
    point.commit(0).unwrap();
    assert_eq!(point.validated_items(5, 0).unwrap(), 1);
    point.commit(1).unwrap();

    let point = ResumePoint::try_open(&d, "job").unwrap();
    assert_eq!(point.validated_items(3, 2).unwrap(), 3);
    assert_eq!(
        point.validated_items(2, 2).unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
}

#[test]
fn legacy_checkpoint_records_normalized_layout_after_next_batch() {
    let d = dir("legacy-layout");
    let checkpoint = d.join("indexing-resume.json");
    fs::write(&checkpoint, br#"{ "job_id": "job", "validated": 1 }"#).unwrap();

    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    let mut seen = Vec::new();
    assert_eq!(
        point
            .process_batches(
                &[0, 1, 2],
                0,
                || Ok(false),
                |batch| {
                    seen.extend_from_slice(batch);
                    Ok(())
                },
            )
            .unwrap(),
        2
    );
    assert_eq!(seen, [1, 2]);

    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    assert_eq!(point.validated_items(3, 1).unwrap(), 3);
    assert_eq!(point.validated_items(3, 0).unwrap(), 3);
    assert_eq!(
        point.commit(3).unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
    assert_eq!(
        point.validated_items(4, 1).unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
}

#[test]
fn invalid_persisted_layout_blocks_strict_reopen() {
    let d = dir("invalid-layout");
    let checkpoint = d.join("indexing-resume.json");
    for layout in [
        r#""total_items": 3, "batch_size": 0"#,
        r#""total_items": 1, "batch_size": 1"#,
    ] {
        let stored = format!(r#"{{ "job_id": "job", "validated": 2, "layout": {{ {layout} }} }}"#);
        fs::write(&checkpoint, &stored).unwrap();
        assert_eq!(
            ResumePoint::try_open(&d, "job").unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(fs::read_to_string(&checkpoint).unwrap(), stored);
    }
}

#[test]
fn corrupt_point_restarts_from_zero() {
    let d = dir("corrupt");
    run(&d, 2);
    fs::write(d.join("indexing-resume.json"), b"{ not json").unwrap();
    assert_eq!(ResumePoint::open(&d, "job").next_batch(), 0);
    assert_eq!(
        ResumePoint::try_open(&d, "job").unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(
        fs::read(d.join("indexing-resume.json")).unwrap(),
        b"{ not json"
    );
}

#[test]
fn other_job_restarts_from_zero() {
    let d = dir("other");
    run(&d, 2);
    assert_eq!(ResumePoint::try_open(&d, "autre").unwrap().next_batch(), 0);
    assert_eq!(ResumePoint::try_open(&d, "job").unwrap().next_batch(), 2);
}

#[cfg(windows)]
#[test]
fn temporarily_unreadable_checkpoint_blocks_resume_until_reopened() {
    use std::os::windows::fs::OpenOptionsExt;

    let d = dir("read-error");
    run(&d, 2);
    let reader = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(d.join("indexing-resume.json"))
        .unwrap();
    assert!(ResumePoint::try_open(&d, "job").is_err());
    drop(reader);
    assert_eq!(run(&d, 10), [2, 3, 4, 5]);
}

#[test]
fn existing_checkpoint_cannot_skip_or_revalidate_batches() {
    let d = dir("sequence");
    let checkpoint = d.join("indexing-resume.json");
    let previous = br#"{ "job_id": "job", "validated": 2 }"#;
    fs::write(&checkpoint, previous).unwrap();

    let mut point = ResumePoint::open(&d, "job");
    assert_eq!(point.next_batch(), 2);
    point.commit(0).unwrap();
    assert_eq!(
        point.commit(3).unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
    assert_eq!(point.next_batch(), 2);
    assert_eq!(fs::read(&checkpoint).unwrap(), previous);

    point.commit(2).unwrap();
    assert_eq!(ResumePoint::open(&d, "job").next_batch(), 3);
}

#[test]
fn failed_checkpoint_write_preserves_last_validated_batch() {
    let d = dir("write-error");
    let mut point = ResumePoint::open(&d, "job");
    point.commit(0).unwrap();

    let temporary = d.join("indexing-resume.json.tmp");
    fs::create_dir(&temporary).unwrap();
    assert!(point.commit(1).is_err());
    assert_eq!(point.next_batch(), 1);
    assert_eq!(ResumePoint::open(&d, "job").next_batch(), 1);

    fs::remove_dir(&temporary).unwrap();
    point.commit(1).unwrap();
    assert_eq!(ResumePoint::open(&d, "job").next_batch(), 2);
}

#[test]
fn reopening_ignores_checkpoint_left_before_rename() {
    let d = dir("before-rename");
    ResumePoint::open(&d, "job").commit(0).unwrap();
    let temporary = d.join("indexing-resume.json.tmp");
    let mut staged = fs::File::create(&temporary).unwrap();
    io::Write::write_all(&mut staged, br#"{ "job_id": "job", "validated": 2 }"#).unwrap();
    staged.sync_all().unwrap();
    drop(staged);

    let mut point = ResumePoint::open(&d, "job");
    assert_eq!(point.next_batch(), 1);
    assert_eq!(
        point.pending(["validé", "à reprendre"]).collect::<Vec<_>>(),
        [(1, "à reprendre")]
    );
    point.commit(1).unwrap();
    assert!(!temporary.exists());
    assert_eq!(ResumePoint::open(&d, "job").next_batch(), 2);
}

#[cfg(windows)]
#[test]
fn failed_checkpoint_rename_preserves_last_validated_batch() {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{FILE_SHARE_READ, FILE_SHARE_WRITE};

    let d = dir("rename-error");
    let checkpoint = d.join("indexing-resume.json");
    let temporary = d.join("indexing-resume.json.tmp");
    let items = [0, 1, 2, 3, 4];
    let mut attempted = Vec::new();
    let mut reported = Vec::new();
    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    point.commit(0).unwrap();
    let previous = fs::read(&checkpoint).unwrap();

    // Garder le point lisible, mais bloquer son remplacement par renommage.
    let reader = fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .open(&checkpoint)
        .unwrap();
    assert!(point
        .process_batches_with_progress(
            &items,
            2,
            || Ok(false),
            |batch| {
                attempted.push(batch[0]);
                Ok(())
            },
            |_| panic!("Progression publiée sans point de reprise"),
        )
        .is_err());
    assert_eq!(attempted, [2]);
    assert!(temporary.is_file());
    assert_eq!(fs::read(&checkpoint).unwrap(), previous);
    assert_eq!(point.next_batch(), 1);
    assert_eq!(ResumePoint::try_open(&d, "job").unwrap().next_batch(), 1);

    drop(reader);
    let mut point = ResumePoint::try_open(&d, "job").unwrap();
    assert_eq!(
        point
            .process_batches_with_progress(
                &items,
                2,
                || Ok(false),
                |batch| {
                    attempted.push(batch[0]);
                    Ok(())
                },
                |validated| {
                    let persisted = ResumePoint::try_open(&d, "job")?;
                    assert_eq!(persisted.next_batch(), validated);
                    reported.push(persisted.validated_items(items.len(), 2)?);
                    Ok(())
                },
            )
            .unwrap(),
        2
    );
    assert_eq!(attempted, [2, 2, 4]);
    assert_eq!(reported, [4, 5]);
    assert!(!temporary.exists());
    assert_eq!(ResumePoint::try_open(&d, "job").unwrap().next_batch(), 3);
}
