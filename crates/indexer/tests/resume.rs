use std::fs;
use std::path::PathBuf;

use photo_finder_indexer::ResumePoint;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("photo-finder-idx013-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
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
