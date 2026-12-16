//! One measured import into a fresh profile in an approved application workspace.
use photo_finder::library::Library;
use source_access::RootRegistry;
use std::io;
use std::num::NonZeroU16;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [source, workspace] = args.as_slice() else {
        return Err("expected source and application workspace".into());
    };
    let mut registry = RootRegistry::new(&[workspace], &[])?;
    let selection = registry.prepare_local_source(source)?;
    let identity = selection.catalog_key();
    let profile = workspace.join(format!("photo-finder-bench-{}", uuid::Uuid::new_v4()));
    let guards = RootRegistry::new(&[workspace], &[source])?;
    guards.ensure_application_directory(&profile)?;
    let _profile_pin = guards.writable_root(&profile)?;
    if profile.read_dir()?.next().is_some() {
        return Err("expected an empty profile".into());
    }

    let library = Library::open(&profile)?;
    let mut reader = library.reader()?;
    let started = Instant::now();
    let (scan, first) = thread::scope(|scope| -> io::Result<_> {
        let import = scope.spawn(|| library.import("benchmark", source, &identity));
        let mut first = None;
        loop {
            let finished_before_query = import.is_finished();
            let page = reader
                .search_gallery("", None, None, NonZeroU16::new(64).unwrap())
                .map_err(io::Error::other)?;
            if !page.entries.is_empty() {
                first = Some((
                    started.elapsed(),
                    page.entries.len(),
                    page.next_after.is_some(),
                ));
                break;
            }
            if finished_before_query {
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
        let scan = import
            .join()
            .map_err(|_| io::Error::other("import panicked"))??;
        Ok((scan, first))
    })?;

    let mut count = 0;
    let mut after = None;
    loop {
        let page =
            reader.search_gallery("", None, after.as_deref(), NonZeroU16::new(64).unwrap())?;
        count += page.entries.len();
        after = page.next_after;
        if after.is_none() {
            break;
        }
    }
    let elapsed = started.elapsed().as_secs_f64();
    if scan.interrupted || count != scan.created || scan.issues > 0 {
        return Err(format!(
            "incomplete import: {count} visible, {} created, {} issues",
            scan.created, scan.issues
        )
        .into());
    }
    let (first_seconds, first_count, more) = first
        .map(|(time, count, more)| (time.as_secs_f64(), count, more))
        .unwrap_or((elapsed, count, false));
    println!(
        "{}",
        serde_json::json!({
            "catalogued_photos": count,
            "seconds": elapsed,
            "first_visible_seconds": first_seconds,
            "partial_gallery_observed": !more && first_count > 0 && first_count < count,
        })
    );
    Ok(())
}
