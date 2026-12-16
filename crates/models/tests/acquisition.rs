use std::cell::Cell;
use std::io::{self, Cursor, Read};

use photo_finder_models::{
    ApprovedModel, HttpsTransport, ModelManifest, ModelStore, ModelTransport,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use source_access::RootRegistry;
use url::Url;
use uuid::Uuid;

struct TestTransport {
    body: Option<&'static [u8]>,
    calls: Cell<usize>,
}

impl TestTransport {
    fn new(body: Option<&'static [u8]>) -> Self {
        Self {
            body,
            calls: Cell::new(0),
        }
    }
}

impl ModelTransport for TestTransport {
    fn get(&self, source: &Url) -> io::Result<Box<dyn Read>> {
        assert_eq!(source.as_str(), "https://models.example.com/model.bin");
        self.calls.set(self.calls.get() + 1);
        match self.body {
            Some(body) => Ok(Box::new(Cursor::new(body))),
            None => Err(io::Error::from(io::ErrorKind::NotConnected)),
        }
    }
}

fn manifest(model: &str, version: &str, body: &[u8]) -> ModelManifest {
    ModelManifest {
        model: model.to_owned(),
        version: version.to_owned(),
        source: "https://models.example.com/model.bin".to_owned(),
        license: "licence synthétique".to_owned(),
        size_bytes: body.len() as u64,
        sha256: format!("{:x}", Sha256::digest(body)),
        preprocessing: json!({"color": "rgb"}),
    }
}

fn approve(model: &str, version: &str, body: &[u8]) -> ApprovedModel {
    ApprovedModel::from_registry(manifest(model, version, body), &["models.example.com"]).unwrap()
}

fn read(mut reader: impl Read) -> Vec<u8> {
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes).unwrap();
    bytes
}

#[test]
fn incomplete_and_corrupt_sessions_remain_inactive_across_restart() {
    let folder = std::env::current_exe().unwrap();
    let folder = folder.parent().unwrap();
    let model = Uuid::new_v4().simple().to_string();
    let old = approve(&model, "v1", b"v1-verified");
    let new = approve(&model, "v2", b"v2-verified");

    {
        let registry = RootRegistry::new(&[folder], &[]).unwrap();
        let store = ModelStore::new(&registry, folder);
        assert!(store.open_cached(&old).unwrap().is_none());
        assert_eq!(
            read(
                store
                    .acquire(&old, &TestTransport::new(Some(b"v1-verified")))
                    .unwrap()
            ),
            b"v1-verified"
        );
        for contents in [b"v2-".as_slice(), b"v2-corrupt!", b"v2-verified-extra"] {
            assert!(matches!(
                store.acquire(&new, &TestTransport::new(Some(contents))),
                Err(error) if error.kind() == io::ErrorKind::InvalidData
            ));
        }
    }

    let registry = RootRegistry::new(&[folder], &[]).unwrap();
    let store = ModelStore::new(&registry, folder);
    let offline = TestTransport::new(None);
    assert!(store.open_cached(&new).unwrap().is_none());
    assert_eq!(read(store.acquire(&old, &offline).unwrap()), b"v1-verified");
    assert_eq!(offline.calls.get(), 0);

    assert_eq!(
        read(
            store
                .acquire(&new, &TestTransport::new(Some(b"v2-verified")))
                .unwrap()
        ),
        b"v2-verified"
    );
    assert_eq!(read(store.acquire(&new, &offline).unwrap()), b"v2-verified");
    assert_eq!(read(store.acquire(&old, &offline).unwrap()), b"v1-verified");
    assert_eq!(offline.calls.get(), 0);
}

#[test]
fn rejects_unknown_authorities_and_path_like_identifiers() {
    for source in [
        "http://models.example.com/model.bin",
        "https://models.example.com.other.example/model.bin",
        "https://models.example.com@other.example/model.bin",
        "https://models.example.com:8443/model.bin",
        "https://models.example.com/model.bin?token=secret",
        "file:///C:/Originals/picture.jpg",
    ] {
        let mut candidate = manifest("synthetic", "v1", b"weights");
        candidate.source = source.to_owned();
        assert!(ApprovedModel::from_registry(candidate, &["models.example.com"]).is_err());
    }
    assert!(ApprovedModel::from_registry(
        manifest("../original", "v1", b"weights"),
        &["models.example.com"]
    )
    .is_err());
}

#[test]
fn concrete_transport_refuses_cleartext() {
    let transport = HttpsTransport::new().unwrap();
    let source = Url::parse("http://127.0.0.1:0/model.bin").unwrap();
    assert!(matches!(
        transport.get(&source),
        Err(error) if error.kind() == io::ErrorKind::InvalidInput
    ));
}

#[test]
fn bundled_models_can_be_inspected_before_installation() {
    let models = photo_finder_models::registered_models().unwrap();
    let find = |name| {
        models
            .iter()
            .map(ApprovedModel::manifest)
            .find(|m| m.model == name)
            .unwrap()
    };
    let yunet = find("yunet");
    assert_eq!(
        (&*yunet.version, &*yunet.license, yunet.size_bytes),
        ("2023mar", "MIT", 232589)
    );
    let sface = find("sface");
    assert_eq!(
        (&*sface.version, &*sface.license, sface.size_bytes),
        ("2021dec", "Apache-2.0", 38696353)
    );
}

#[test]
fn altered_published_weights_are_unavailable_offline() {
    use source_access::create_output;
    use std::io::Write;

    let executable = std::env::current_exe().unwrap();
    let folder = executable.parent().unwrap();
    let registry = RootRegistry::new(&[folder], &[]).unwrap();
    let id = Uuid::new_v4().simple().to_string();
    let model = approve(&id, "v1", b"verified");
    let marker = serde_json::to_vec(model.manifest()).unwrap();
    let generation = format!(
        "model-{:x}-{}",
        Sha256::digest(&marker),
        Uuid::new_v4().simple()
    );
    {
        let root = registry.writable_root(folder).unwrap();
        for (extension, contents) in [("bin", b"tampered".as_slice()), ("json", &marker)] {
            let mut file = create_output(&root, &format!("{generation}.{extension}")).unwrap();
            file.write_all(contents).unwrap();
            file.sync_all().unwrap();
        }
    }
    let store = ModelStore::new(&registry, folder);
    assert!(store.open_cached(&model).unwrap().is_none());
    let offline = TestTransport::new(None);
    assert!(
        matches!(store.acquire(&model, &offline), Err(error) if error.kind() == io::ErrorKind::NotConnected)
    );
}
