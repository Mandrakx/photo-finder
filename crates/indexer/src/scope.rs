use std::io;
use std::path::{Component, Path};

/// Règles d'inclusion par dossier, avec héritage de la règle la plus proche.
#[derive(Clone, Debug)]
pub struct FolderScope(Vec<(String, bool)>);

fn key(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/").to_uppercase()
}

fn under(path: &str, parent: &str) -> bool {
    parent.is_empty()
        || path == parent
        || path
            .strip_prefix(parent)
            .is_some_and(|tail| tail.starts_with('/'))
}

impl FolderScope {
    pub fn new(rules: impl IntoIterator<Item = (String, bool)>) -> io::Result<Self> {
        let mut entries = Vec::new();
        for (path, included) in rules {
            let path = Path::new(&path);
            if !path
                .components()
                .all(|part| matches!(part, Component::Normal(_)))
            {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            let normalized = path
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            entries.push((normalized.to_uppercase(), included));
        }
        entries.sort_unstable_by(|a, b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0)));
        if entries.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        Ok(Self(entries))
    }

    pub(crate) fn includes_file(&self, file: &Path) -> bool {
        self.includes_folder(file.parent().unwrap_or_else(|| Path::new("")))
    }

    pub fn includes_folder(&self, folder: &Path) -> bool {
        let key = key(folder);
        self.0
            .iter()
            .find(|(parent, _)| under(&key, parent))
            .is_some_and(|(_, included)| *included)
    }

    pub fn visits(&self, folder: &Path) -> bool {
        if self.includes_folder(folder) {
            return true;
        }
        let folder = key(folder);
        self.0
            .iter()
            .any(|(path, included)| *included && under(path, &folder))
    }
}
