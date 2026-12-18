use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

const UNKNOWN_CODE: &str = "INTERNAL_ERROR";

static ERROR_CODES: LazyLock<BTreeMap<String, ErrorDefinition>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../contracts/v1/error-codes.json"))
        .expect("error-codes.json must contain the public error definitions")
});

#[derive(Deserialize)]
struct ErrorDefinition {
    message: String,
    retryable: bool,
}

#[derive(Serialize)]
pub struct PublicError {
    code: &'static str,
    message: &'static str,
    retryable: bool,
    correlation_id: String,
}

impl PublicError {
    pub fn from_code(code: &str) -> Self {
        let (code, definition) = ERROR_CODES
            .get_key_value(code)
            .or_else(|| ERROR_CODES.get_key_value(UNKNOWN_CODE))
            .expect("the public error registry must define INTERNAL_ERROR");
        Self {
            code,
            message: &definition.message,
            retryable: definition.retryable,
            correlation_id: Uuid::new_v4().to_string(),
        }
    }

    pub fn code(&self) -> &'static str {
        self.code
    }

    pub fn correlation_id(&self) -> &str {
        &self.correlation_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_registry_for_all_public_codes() {
        for (code, definition) in ERROR_CODES.iter() {
            let error = PublicError::from_code(code);
            assert_eq!(error.code, code);
            assert_eq!(error.message, definition.message);
            assert_eq!(error.retryable, definition.retryable);
            assert!(!error.message.is_empty());
            assert!(Uuid::parse_str(&error.correlation_id).is_ok());
        }
        for code in ["SOURCE_OFFLINE", "GPU_MEMORY", "DISK_FULL"] {
            assert!(PublicError::from_code(code).retryable, "{code}");
        }
        assert!(!PublicError::from_code("UNSAFE_DESTINATION").retryable);
    }

    #[test]
    fn redacts_unknown_diagnostics_and_creates_distinct_correlation_ids() {
        let raw_error = r"Erreur \\nas-fictif\privé pour Personne Test (12.50, -9.25)";
        let error = PublicError::from_code(raw_error);
        let later_error = PublicError::from_code(raw_error);
        assert_eq!(error.code, UNKNOWN_CODE);
        assert!(!error.retryable);
        assert_ne!(error.correlation_id, later_error.correlation_id);
        let serialized = serde_json::to_string(&error).unwrap();
        for private_fragment in ["nas-fictif", "privé", "Personne Test", "12.50", "-9.25"] {
            assert!(!serialized.contains(private_fragment));
        }
    }
}
