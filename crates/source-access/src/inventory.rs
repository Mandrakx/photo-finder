use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::vec::IntoIter;
use std::{fs::Metadata, io};

use crate::windows_access::{DirectoryChain, DirectoryEntry, DirectoryEnumeration};
use crate::windows_names::is_simple_name;
use crate::{OriginalReader, RootRegistry};

/// Résultat interne d’inventaire. Les chemins relatifs restent dans le moteur.
#[derive(Debug)]
pub enum InventoryEntry {
    File {
        relative_path: PathBuf,
        byte_size: u64,
        modified: SystemTime,
    },
    /// Ce fichier ou ce sous-arbre n’a pas pu être vérifié. Il ne prouve aucune absence.
    Incomplete {
        relative_path: PathBuf,
        reason: io::ErrorKind,
    },
}

struct Frame {
    path: PathBuf,
    directory: DirectoryEnumeration,
    pending: IntoIter<DirectoryEntry>,
}

/// Parcours reprenable entre deux appels, limité à une racine inscrite et épinglée.
pub struct SourceInventory<'a> {
    stack: Vec<Frame>,
    current_file: Option<DirectoryEntry>,
    buffer: Box<[u64]>,
    _root: DirectoryChain,
    _registry: &'a RootRegistry,
}

impl<'a> SourceInventory<'a> {
    pub(crate) fn new(registry: &'a RootRegistry, root: DirectoryChain) -> io::Result<Self> {
        Ok(Self {
            stack: vec![Frame {
                path: PathBuf::new(),
                directory: root.enumerate()?,
                pending: Vec::new().into_iter(),
            }],
            current_file: None,
            buffer: vec![0; 8192].into_boxed_slice(),
            _root: root,
            _registry: registry,
        })
    }

    /// Ouvre le dernier fichier émis avant de poursuivre le parcours.
    /// Le parent reste épinglé et l’identité du fichier est contrôlée sur le handle de lecture.
    pub fn open_current_file(&self) -> io::Result<(OriginalReader, Metadata)> {
        let frame = self.stack.last().ok_or(io::ErrorKind::NotFound)?;
        let entry = self.current_file.as_ref().ok_or(io::ErrorKind::NotFound)?;
        let (file, metadata) = frame.directory.read_file(entry)?;
        Ok((OriginalReader { file }, metadata))
    }
}

impl Iterator for SourceInventory<'_> {
    type Item = InventoryEntry;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_visiting(|_| true)
    }
}

impl SourceInventory<'_> {
    pub fn next_visiting(&mut self, visit: impl FnMut(&Path) -> bool) -> Option<InventoryEntry> {
        self.next_selecting(visit, |_| true)
    }

    /// Applies a filename filter to files and to names that cannot be traversed.
    /// Real directory enumeration errors are always reported.
    pub fn next_selecting(
        &mut self,
        mut visit: impl FnMut(&Path) -> bool,
        mut select_name: impl FnMut(&Path) -> bool,
    ) -> Option<InventoryEntry> {
        self.current_file = None;
        loop {
            let frame = self.stack.last_mut()?;
            let Some(entry) = frame.pending.next() else {
                match frame.directory.next_page(&mut self.buffer) {
                    Ok(Some(entries)) => frame.pending = entries.into_iter(),
                    Ok(None) => {
                        self.stack.pop();
                    }
                    Err(error) => {
                        let frame = self.stack.pop().unwrap();
                        return Some(incomplete(frame.path, error));
                    }
                }
                continue;
            };
            if !entry.name.to_str().is_some_and(is_simple_name) {
                if !select_name(Path::new(&entry.name)) {
                    continue;
                }
                return Some(InventoryEntry::Incomplete {
                    relative_path: frame.path.clone(),
                    reason: io::ErrorKind::InvalidData,
                });
            }
            let relative_path = frame.path.join(&entry.name);
            if entry.is_directory() && !visit(&relative_path) {
                continue;
            }
            if entry.is_redirected() {
                if !select_name(Path::new(&entry.name)) {
                    continue;
                }
                return Some(InventoryEntry::Incomplete {
                    relative_path,
                    reason: io::ErrorKind::Unsupported,
                });
            }
            if entry.is_directory() {
                let directory = match frame.directory.child(&entry) {
                    Ok(directory) => directory,
                    Err(error) => return Some(incomplete(relative_path, error)),
                };
                if self
                    .stack
                    .iter()
                    .any(|parent| parent.directory.identity() == directory.identity())
                {
                    return Some(InventoryEntry::Incomplete {
                        relative_path,
                        reason: io::ErrorKind::InvalidData,
                    });
                }
                self.stack.push(Frame {
                    path: relative_path,
                    directory,
                    pending: Vec::new().into_iter(),
                });
                continue;
            }
            if !select_name(Path::new(&entry.name)) {
                continue;
            }
            return Some(
                match frame
                    .directory
                    .inspect_file(&entry)
                    .and_then(|metadata| Ok((metadata.len(), metadata.modified()?)))
                {
                    Ok((byte_size, modified)) => {
                        self.current_file = Some(entry);
                        InventoryEntry::File {
                            relative_path,
                            byte_size,
                            modified,
                        }
                    }
                    Err(error) => incomplete(relative_path, error),
                },
            );
        }
    }
}

fn incomplete(relative_path: PathBuf, error: io::Error) -> InventoryEntry {
    InventoryEntry::Incomplete {
        relative_path,
        reason: error.kind(),
    }
}
