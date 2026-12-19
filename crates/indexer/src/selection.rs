use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use source_access::{InventoryEntry, RootRegistry, SourceInventory};

use crate::PhotoFormat;

const HEADER_BYTES: u64 = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelectionIssue {
    Incomplete(io::ErrorKind),
    ChangedSinceInventory,
    IncompatibleContent(PhotoFormat),
}

#[derive(Debug)]
pub enum SelectionEntry {
    Photo {
        relative_path: PathBuf,
        format: PhotoFormat,
        byte_size: u64,
        modified: SystemTime,
    },
    Issue {
        relative_path: PathBuf,
        issue: SelectionIssue,
    },
}

/// Explore une racine inscrite et applique les exclusions du moteur aux chemins relatifs.
/// Les fichiers temporaires et les extensions hors périmètre sont ignorés.
pub fn select_photos<'a, F>(
    registry: &'a RootRegistry,
    root: &Path,
    is_excluded: F,
) -> io::Result<PhotoSelection<'a, F>>
where
    F: FnMut(&Path) -> bool,
{
    Ok(PhotoSelection {
        inventory: registry.inventory(root)?,
        is_excluded,
        visit_directory: Box::new(always_visit),
        header: Vec::with_capacity(HEADER_BYTES as usize),
    })
}

fn always_visit(_: &Path) -> bool {
    true
}

pub(crate) fn scoped_photos<'a, F: FnMut(&Path) -> bool>(
    registry: &'a RootRegistry,
    root: &Path,
    is_excluded: F,
    visit_directory: impl FnMut(&Path) -> bool + 'a,
) -> io::Result<PhotoSelection<'a, F>> {
    let mut selection = select_photos(registry, root, is_excluded)?;
    selection.visit_directory = Box::new(visit_directory);
    Ok(selection)
}

pub struct PhotoSelection<'a, F> {
    inventory: SourceInventory<'a>,
    is_excluded: F,
    visit_directory: Box<dyn FnMut(&Path) -> bool + 'a>,
    header: Vec<u8>,
}

impl<F: FnMut(&Path) -> bool> Iterator for PhotoSelection<'_, F> {
    type Item = SelectionEntry;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self
                .inventory
                .next_selecting(&mut self.visit_directory, |name| {
                    PhotoFormat::from_path(name).is_some()
                })? {
                InventoryEntry::Incomplete {
                    relative_path,
                    reason,
                } => {
                    if !(self.is_excluded)(&relative_path) {
                        return Some(SelectionEntry::Issue {
                            relative_path,
                            issue: SelectionIssue::Incomplete(reason),
                        });
                    }
                }
                InventoryEntry::File {
                    relative_path,
                    byte_size,
                    modified,
                } => {
                    if (self.is_excluded)(&relative_path) {
                        continue;
                    }
                    let Some(format) = PhotoFormat::from_path(&relative_path) else {
                        continue;
                    };
                    let candidate = self.inspect(format, byte_size, modified);
                    return Some(match candidate {
                        Ok(()) => SelectionEntry::Photo {
                            relative_path,
                            format,
                            byte_size,
                            modified,
                        },
                        Err(issue) => SelectionEntry::Issue {
                            relative_path,
                            issue,
                        },
                    });
                }
            }
        }
    }
}

impl<F> PhotoSelection<'_, F> {
    fn inspect(
        &mut self,
        format: PhotoFormat,
        byte_size: u64,
        modified: SystemTime,
    ) -> Result<(), SelectionIssue> {
        let io_issue = |error: io::Error| SelectionIssue::Incomplete(error.kind());
        let (reader, metadata) = self.inventory.open_current_file().map_err(io_issue)?;
        if metadata.len() != byte_size || metadata.modified().map_err(io_issue)? != modified {
            return Err(SelectionIssue::ChangedSinceInventory);
        }
        self.header.clear();
        reader
            .take(HEADER_BYTES)
            .read_to_end(&mut self.header)
            .map_err(io_issue)?;
        if format.matches_header(&self.header) {
            Ok(())
        } else {
            Err(SelectionIssue::IncompatibleContent(format))
        }
    }
}
