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
    let (source, workspace, profile_id, search) = match args.as_slice() {
        [source, workspace] => (source, workspace, uuid::Uuid::new_v4(), None),
        [source, workspace, id] => (source, workspace, parse_id(id)?, None),
        [source, workspace, id, flag, query] if flag.as_os_str() == "--search" => (
            source,
            workspace,
            parse_id(id)?,
            Some(query.to_str().ok_or("invalid query")?),
        ),
        _ => return Err("expected source and application workspace".into()),
    };
    let mut registry = RootRegistry::new(&[workspace], &[])?;
    let selection = registry.prepare_local_source(source)?;
    let identity = selection.catalog_key();
    let profile = workspace.join(format!("photo-finder-bench-{profile_id}"));
    let guards = RootRegistry::new(&[workspace], &[source])?;
    if let Some(query) = search {
        let _profile_pin = guards.writable_root(&profile)?;
        return measure_search(&profile, query);
    }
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

fn parse_id(path: &std::path::Path) -> Result<uuid::Uuid, Box<dyn std::error::Error>> {
    Ok(uuid::Uuid::parse_str(
        path.to_str().ok_or("invalid profile ID")?,
    )?)
}

fn measure_search(
    profile: &std::path::Path,
    query: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let opening = Instant::now();
    let library = Library::open(profile)?;
    let mut reader = library.reader()?;
    let open_seconds = opening.elapsed().as_secs_f64();
    let mut timed_query = || -> Result<_, Box<dyn std::error::Error>> {
        let started = Instant::now();
        let page = reader.search_gallery(query, None, None, NonZeroU16::new(64).unwrap())?;
        let elapsed = started.elapsed().as_secs_f64();
        if page.next_after.is_some() {
            return Err("choose a selective query with at most 64 expected results".into());
        }
        Ok((page.entries, elapsed))
    };
    let (reference, first_seconds) = timed_query()?;
    let mut warm_seconds = Vec::new();
    for _ in 0..10 {
        let (cards, elapsed) = timed_query()?;
        if cards != reference {
            return Err("gallery results changed between queries".into());
        }
        warm_seconds.push(elapsed);
    }
    let names: Vec<_> = reference.into_iter().map(|photo| photo.name).collect();
    println!(
        "{}",
        serde_json::json!({
            "open_seconds": open_seconds,
            "first_query_seconds": first_seconds,
            "warm_query_seconds": warm_seconds,
            "result_count": names.len(),
            "result_names": names,
            "os_cache": "uncontrolled",
        })
    );
    Ok(())
}
