use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    version: u32,
    id: String,
    result: Option<Value>,
    error: Option<Value>,
}

#[test]
#[ignore = "requires PHOTO_FINDER_TEST_PYTHON pointing to Python 3.12"]
fn exchanges_correlated_messages_with_python_over_standard_streams() {
    let python = std::env::var_os("PHOTO_FINDER_TEST_PYTHON").expect("set the worker Python path");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut child = Command::new(python)
        .args(["-B", "-m", "core", "--stdio"])
        .current_dir(root.join("worker"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the local worker");

    let requests = [
        json!({"version": 2, "id": "r7", "method": "hello", "params": {}}),
        json!({"version": 1, "id": "r8", "method": "hello", "params": {}}),
        json!({"version": 1, "id": "r9", "method": "hello", "params": {"unexpected": true}}),
    ];
    let mut stdin = child.stdin.take().unwrap();
    for request in &requests {
        writeln!(stdin, "{request}").unwrap();
    }
    drop(stdin);

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let replies: Vec<Envelope> = std::str::from_utf8(&output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(replies.len(), requests.len());

    for (reply, request) in replies.iter().zip(&requests) {
        assert_eq!(reply.version, 1);
        assert_eq!(reply.id, request["id"]);
    }

    let registry: Value =
        serde_json::from_str(include_str!("../../contracts/v1/error-codes.json")).unwrap();
    for (reply, expected_code) in [
        (&replies[0], "VERSION_MISMATCH"),
        (&replies[2], "INVALID_REQUEST"),
    ] {
        assert!(reply.result.is_none());
        let error = reply.error.as_ref().expect("expected a protocol error");
        assert_eq!(error["code"], expected_code);
        assert_eq!(error["message"], registry[expected_code]["message"]);
        assert_eq!(error["retryable"], false);
        assert!(uuid::Uuid::parse_str(error["correlation_id"].as_str().unwrap()).is_ok());
    }
    assert!(replies[1].error.is_none());
    let result = replies[1]
        .result
        .as_ref()
        .expect("expected the hello result");
    assert_eq!(
        result,
        &json!({"versions": [1], "models": [], "devices": []})
    );
}
