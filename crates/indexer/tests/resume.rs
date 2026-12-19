use std::{fs, io, path::PathBuf};

use photo_finder_indexer::ResumePoint;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("photo-finder-idx013-{}-{name}", std::process::id()));
    fs::create_dir(&d).unwrap();
    d
}

fn run(dir: &std::path::Path, stop_after: usize) -> Vec<usize> {
    let mut point = ResumePoint::open(dir, "job");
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
    assert_eq!(ResumePoint::open(&d, "job").next_batch(), 0);
}

#[test]
fn corrupt_point_restarts_from_zero() {
    let d = dir("corrupt");
    run(&d, 2);
    fs::write(d.join("indexing-resume.json"), b"{ not json").unwrap();
    assert_eq!(ResumePoint::open(&d, "job").next_batch(), 0);
}

#[test]
fn other_job_restarts_from_zero() {
    let d = dir("other");
    run(&d, 2);
    assert_eq!(ResumePoint::open(&d, "autre").next_batch(), 0);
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
