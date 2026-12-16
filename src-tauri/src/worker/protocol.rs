use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashSet};
use std::sync::LazyLock;
use uuid::Uuid;

pub(super) const MAX_FRAME: usize = 64 * 1024;

pub(super) fn token(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Model {
    pub model: String,
    pub model_version: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capabilities {
    pub versions: Vec<u32>,
    pub models: Vec<Model>,
    pub devices: Vec<String>,
}

impl Capabilities {
    pub(super) fn negotiate(value: Value) -> Result<Self, WorkerError> {
        let caps: Self = serde_json::from_value(value).map_err(|_| WorkerError::InvalidReply)?;
        if !caps.versions.contains(&1) {
            return Err(WorkerError::VersionMismatch);
        }
        if caps.versions.contains(&0)
            || caps.versions.iter().collect::<HashSet<_>>().len() != caps.versions.len()
            || caps.devices.iter().collect::<HashSet<_>>().len() != caps.devices.len()
            || !caps.devices.iter().all(|s| token(s))
            || !caps
                .models
                .iter()
                .all(|m| token(&m.model) && token(&m.model_version))
        {
            return Err(WorkerError::InvalidReply);
        }
        Ok(caps)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InferenceInput<'a> {
    InputRef(&'a str),
    Text(&'a str),
}

#[derive(Serialize)]
pub struct InferenceItem<'a> {
    pub item_id: &'a str,
    #[serde(flatten)]
    pub input: InferenceInput<'a>,
}

#[derive(Serialize)]
pub struct InferenceBatch<'a> {
    pub model: &'a str,
    pub model_version: &'a str,
    pub items: &'a [InferenceItem<'a>],
}

#[derive(Debug, PartialEq, Eq)]
pub enum WorkerError {
    InvalidRequest,
    InvalidReply,
    VersionMismatch,
    Busy,
    Closed,
    Cancelled,
    TimedOut,
    Remote(RemoteError),
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RemoteError {
    pub code: String,
    pub message: String,
    pub retryable: bool,
    pub correlation_id: String,
}

impl RemoteError {
    pub(super) fn validate(self) -> Result<Self, WorkerError> {
        static REGISTRY: LazyLock<Value> = LazyLock::new(|| {
            serde_json::from_str(include_str!("../../../contracts/v1/error-codes.json")).unwrap()
        });
        let Some(entry) = REGISTRY.get(&self.code) else {
            return Err(WorkerError::InvalidReply);
        };
        if entry["message"] != self.message
            || entry["retryable"] != self.retryable
            || Uuid::parse_str(&self.correlation_id).is_err()
        {
            return Err(WorkerError::InvalidReply);
        }
        Ok(self)
    }
}

pub(super) type ItemReplies = BTreeMap<String, Result<Map<String, Value>, WorkerError>>;
pub type InferenceResults = BTreeMap<String, Result<Map<String, Value>, RemoteError>>;

/// Expected item IDs and the vector dimension from the selected model manifest.
/// For models without a vector output the caller supplies None.
pub(super) struct Expected {
    version: String,
    items: HashSet<String>,
    dimension: Option<usize>,
}

impl Expected {
    pub(super) fn new(
        batch: &InferenceBatch<'_>,
        dimension: Option<usize>,
    ) -> Result<Self, WorkerError> {
        if !token(batch.model)
            || !token(batch.model_version)
            || batch.items.is_empty()
            || batch.items.len() > MAX_FRAME / r#"{"item_id":"i","text":""}"#.len()
            || dimension == Some(0)
        {
            return Err(WorkerError::InvalidRequest);
        }
        let mut items = HashSet::new();
        for item in batch.items {
            if !token(item.item_id)
                || matches!(item.input, InferenceInput::InputRef(r) if !token(r))
                || !items.insert(item.item_id.to_owned())
            {
                return Err(WorkerError::InvalidRequest);
            }
        }
        Ok(Self {
            version: batch.model_version.into(),
            items,
            dimension,
        })
    }

    pub(super) fn check(mut self, result: Value) -> Result<ItemReplies, WorkerError> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Batch {
            model_version: String,
            items: Vec<Value>,
        }
        let batch: Batch = serde_json::from_value(result).map_err(|_| WorkerError::InvalidReply)?;
        if batch.model_version != self.version {
            return Err(WorkerError::InvalidReply);
        }
        let mut results = BTreeMap::new();
        for item in batch.items {
            let Value::Object(mut item) = item else {
                return Err(WorkerError::InvalidReply);
            };
            let Some(Value::String(id)) = item.remove("item_id") else {
                return Err(WorkerError::InvalidReply);
            };
            if !self.items.remove(&id) {
                return Err(WorkerError::InvalidReply);
            }
            results.insert(id, check_item(item, self.dimension));
        }
        if !self.items.is_empty() {
            return Err(WorkerError::InvalidReply);
        }
        Ok(results)
    }
}

fn check_item(
    mut item: Map<String, Value>,
    dimension: Option<usize>,
) -> Result<Map<String, Value>, WorkerError> {
    if item.len() != 1 {
        return Err(WorkerError::InvalidReply);
    }
    if let Some(error) = item.remove("error") {
        let remote: RemoteError =
            serde_json::from_value(error).map_err(|_| WorkerError::InvalidReply)?;
        return Err(WorkerError::Remote(remote.validate()?));
    }
    let Some(Value::Object(output)) = item.remove("output") else {
        return Err(WorkerError::InvalidReply);
    };
    match (output.get("vector"), dimension) {
        (None, None) => Ok(output),
        (Some(Value::Array(v)), Some(n))
            if v.len() == n && v.iter().all(|x| x.as_f64().is_some_and(f64::is_finite)) =>
        {
            Ok(output)
        }
        _ => Err(WorkerError::InvalidReply),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Envelope {
    #[serde(rename = "id")]
    _id: String,
    version: u32,
    #[serde(flatten)]
    body: Reply,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Reply {
    Result(Value),
    Error(RemoteError),
}

impl Envelope {
    pub(super) fn unpack(self) -> Result<Value, WorkerError> {
        if self.version != 1 {
            return Err(WorkerError::VersionMismatch);
        }
        match self.body {
            Reply::Result(result) => Ok(result),
            Reply::Error(error) => Err(WorkerError::Remote(error.validate()?)),
        }
    }
}
