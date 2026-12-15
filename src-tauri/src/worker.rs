use crate::PublicError;

/// Session du worker. Sa création exige un lancement dont le confinement est établi.
pub enum WorkerSession {}

/// Ouvre la session du worker de production.
///
/// Le déploiement actuel ne fournit aucun environnement Windows confiné vérifié.
pub fn start_worker() -> Result<WorkerSession, PublicError> {
    Err(PublicError::from_code("UNSAFE_DESTINATION"))
}
