use photo_finder::start_worker;
use serde_json::Value;

#[test]
fn unavailable_confinement_refuses_to_open_a_worker_session() {
    let refusal = match start_worker() {
        Ok(_) => panic!("a session requires verified confinement"),
        Err(refusal) => serde_json::to_value(refusal).unwrap(),
    };

    let registry: Value =
        serde_json::from_str(include_str!("../../contracts/v1/error-codes.json")).unwrap();
    assert_eq!(refusal["code"], "UNSAFE_DESTINATION");
    assert_eq!(
        refusal["message"],
        registry["UNSAFE_DESTINATION"]["message"]
    );
    assert_eq!(refusal["retryable"], false);
    assert!(uuid::Uuid::parse_str(refusal["correlation_id"].as_str().unwrap()).is_ok());
}
