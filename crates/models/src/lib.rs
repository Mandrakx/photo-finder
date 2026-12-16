//! Acquisition explicite de versions vérifiées dans le stockage local des modèles.

use std::fs;
use std::io::{self, Read, Seek, Write};
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use source_access::{create_output, open_original, OriginalReader, RootRegistry, SourceRef};
use url::{Host, Url};
use uuid::Uuid;

const MAX_MANIFEST_BYTES: u64 = 64 * 1024;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ModelManifest {
    pub model: String,
    pub version: String,
    pub source: String,
    pub license: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub preprocessing: serde_json::Value,
}

/// Le manifeste provient du registre livré par l’application.
/// L’URL est vérifiée avec la liste des hôtes autorisés par ce registre.
pub struct ApprovedModel {
    manifest: ModelManifest,
    source: Url,
    marker: Vec<u8>,
    prefix: String,
}

impl ApprovedModel {
    pub fn from_registry(manifest: ModelManifest, allowed_hosts: &[&str]) -> io::Result<Self> {
        let source = Url::parse(&manifest.source).map_err(|_| invalid_manifest())?;
        if !is_download_url(&source)
            || !matches!(source.host(), Some(Host::Domain(host)) if allowed_hosts.contains(&host))
            || !is_token(&manifest.model)
            || !is_token(&manifest.version)
            || manifest.license.trim().is_empty()
            || manifest.size_bytes == 0
            || manifest.sha256.len() != 64
            || !manifest.sha256.bytes().all(is_lower_hex)
            || !manifest.preprocessing.is_object()
        {
            return Err(invalid_manifest());
        }

        let marker = serde_json::to_vec(&manifest).map_err(|_| invalid_manifest())?;
        if marker.len() as u64 > MAX_MANIFEST_BYTES {
            return Err(invalid_manifest());
        }
        let prefix = format!("model-{:x}-", Sha256::digest(&marker));
        Ok(Self {
            manifest,
            source,
            marker,
            prefix,
        })
    }

    pub fn manifest(&self) -> &ModelManifest {
        &self.manifest
    }
}

/// Versions livrées avec l’application, consultables hors ligne avant toute installation.
pub fn registered_models() -> io::Result<Vec<ApprovedModel>> {
    let manifests: Vec<ModelManifest> =
        serde_json::from_str(include_str!("../registry.json")).map_err(|_| invalid_manifest())?;
    manifests
        .into_iter()
        .map(|manifest| ApprovedModel::from_registry(manifest, &["media.githubusercontent.com"]))
        .collect()
}

fn is_download_url(source: &Url) -> bool {
    source.scheme() == "https"
        && matches!(source.host(), Some(Host::Domain(_)))
        && source.port().is_none()
        && source.username().is_empty()
        && source.password().is_none()
        && source.query().is_none()
        && source.fragment().is_none()
        && source.path() != "/"
}

fn is_token(value: &str) -> bool {
    (1..=64).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn is_lower_hex(byte: u8) -> bool {
    byte.is_ascii_digit() || matches!(byte, b'a'..=b'f')
}

/// Transport détenu par le moteur. Il lit l’URL approuvée sans redirection,
/// sans authentification et sans transmettre de données supplémentaires.
pub trait ModelTransport {
    fn get(&self, source: &Url) -> io::Result<Box<dyn Read>>;
}

pub struct HttpsTransport(reqwest::blocking::Client);

impl HttpsTransport {
    pub fn new() -> io::Result<Self> {
        reqwest::blocking::Client::builder()
            .https_only(true)
            .min_tls_version(reqwest::tls::Version::TLS_1_2)
            .redirect(reqwest::redirect::Policy::none())
            .referer(false)
            .no_proxy()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(15 * 60))
            .build()
            .map(Self)
            .map_err(|_| io::Error::other("Transport HTTPS indisponible."))
    }
}

impl ModelTransport for HttpsTransport {
    fn get(&self, source: &Url) -> io::Result<Box<dyn Read>> {
        if !is_download_url(source) {
            return Err(invalid_manifest());
        }
        let response = self
            .0
            .get(source.clone())
            .send()
            .map_err(|_| io::Error::other("Téléchargement du modèle interrompu."))?;
        if response.status() != reqwest::StatusCode::OK {
            return Err(io::Error::other("Réponse HTTPS du modèle refusée."));
        }
        Ok(Box::new(response))
    }
}

pub struct ModelStore<'a> {
    registry: &'a RootRegistry,
    location: &'a Path,
}

impl<'a> ModelStore<'a> {
    pub fn new(registry: &'a RootRegistry, location: &'a Path) -> Self {
        Self { registry, location }
    }

    /// Ouvre uniquement une version publiée et vérifiée. Aucune opération réseau.
    pub fn open_cached(&self, model: &ApprovedModel) -> io::Result<Option<OriginalReader>> {
        let _root = self
            .registry
            .writable_root(self.location)
            .map_err(unsafe_destination)?;
        for entry in fs::read_dir(self.location)? {
            let name = entry?.file_name();
            let Some(name) = name.to_str() else { continue };
            let Some(session) = name
                .strip_prefix(&model.prefix)
                .and_then(|name| name.strip_suffix(".json"))
            else {
                continue;
            };
            if session.len() != 32 || !session.bytes().all(is_lower_hex) {
                continue;
            }
            if let Some(reader) = self.open_generation(model, &format!("{}{session}", model.prefix))
            {
                return Ok(Some(reader));
            }
        }
        Ok(None)
    }

    /// À appeler sur demande d’installation. Une version en cache n’appelle pas le transport.
    pub fn acquire(
        &self,
        model: &ApprovedModel,
        transport: &impl ModelTransport,
    ) -> io::Result<OriginalReader> {
        if let Some(reader) = self.open_cached(model)? {
            return Ok(reader);
        }
        let root = self
            .registry
            .writable_root(self.location)
            .map_err(unsafe_destination)?;
        let generation = format!("{}{}", model.prefix, Uuid::new_v4().simple());
        let mut source = transport.get(&model.source)?;
        let mut artifact =
            create_output(&root, &format!("{generation}.bin")).map_err(unsafe_destination)?;
        copy_verified(&mut source, &mut artifact, &model.manifest)?;
        artifact.sync_all()?;
        drop(artifact);

        // Revérifie via le handle de lecture qui sera conservé après la publication.
        let reader = self.open_artifact(&generation, &model.manifest)?;
        let mut marker =
            create_output(&root, &format!("{generation}.json")).map_err(unsafe_destination)?;
        marker.write_all(&model.marker)?;
        marker.sync_all()?;
        Ok(reader)
    }

    fn open_generation(&self, model: &ApprovedModel, generation: &str) -> Option<OriginalReader> {
        let (reader, metadata) = self.open_file(&format!("{generation}.json")).ok()?;
        if metadata.len() != model.marker.len() as u64 {
            return None;
        }
        let mut marker = Vec::new();
        reader
            .take(MAX_MANIFEST_BYTES + 1)
            .read_to_end(&mut marker)
            .ok()?;
        if marker != model.marker {
            return None;
        }
        self.open_artifact(generation, &model.manifest).ok()
    }

    fn open_artifact(
        &self,
        generation: &str,
        manifest: &ModelManifest,
    ) -> io::Result<OriginalReader> {
        let (mut reader, metadata) = self.open_file(&format!("{generation}.bin"))?;
        if metadata.len() != manifest.size_bytes {
            return Err(invalid_artifact());
        }
        copy_verified(&mut reader, &mut io::sink(), manifest)?;
        reader.rewind()?;
        Ok(reader)
    }

    fn open_file(&self, name: &str) -> io::Result<(OriginalReader, fs::Metadata)> {
        open_original(&SourceRef::from_path(self.location.join(name))?)
    }
}

fn copy_verified(
    source: &mut impl Read,
    destination: &mut impl Write,
    manifest: &ModelManifest,
) -> io::Result<()> {
    let mut digest = Sha256::new();
    let mut remaining = manifest.size_bytes;
    let mut buffer = [0; 64 * 1024];
    while remaining > 0 {
        let limit = remaining.min(buffer.len() as u64) as usize;
        let count = source.read(&mut buffer[..limit])?;
        if count == 0 {
            return Err(invalid_artifact());
        }
        destination.write_all(&buffer[..count])?;
        digest.update(&buffer[..count]);
        remaining -= count as u64;
    }
    if source.read(&mut buffer[..1])? != 0 || format!("{:x}", digest.finalize()) != manifest.sha256
    {
        return Err(invalid_artifact());
    }
    Ok(())
}

fn invalid_manifest() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "Manifeste du modèle invalide.")
}

fn invalid_artifact() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Taille ou empreinte du modèle incorrecte.",
    )
}

fn unsafe_destination(_: source_access::UnsafeDestination) -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        "Destination des modèles non vérifiée.",
    )
}
