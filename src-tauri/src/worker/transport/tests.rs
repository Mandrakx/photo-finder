use super::*;
use serde_json::json;
use std::io::{pipe, PipeReader, PipeWriter};

const SECOND: Duration = Duration::from_secs(2);

struct Peer {
    transport: Transport,
    requests: BufReader<PipeReader>,
    replies: PipeWriter,
}

impl Peer {
    fn new() -> Self {
        let (reader, input) = pipe().unwrap();
        let (output, writer) = pipe().unwrap();
        Self {
            transport: Transport::open(input, output, Vec::new()).unwrap(),
            requests: BufReader::new(reader),
            replies: writer,
        }
    }
    fn request(&mut self) -> Value {
        let mut line = Vec::new();
        self.requests.read_until(b'\n', &mut line).unwrap();
        serde_json::from_slice(&line).unwrap()
    }
    fn reply(&mut self, id: &str, body: Value) {
        writeln!(
            self.replies,
            "{}",
            json!({"version":1,"id":id,"result":body})
        )
        .unwrap();
    }
    fn infer(&self, item_id: &str, timeout: Duration) -> WorkerRequest {
        let items = [InferenceItem {
            item_id,
            input: InferenceInput::InputRef("tmp9"),
        }];
        self.transport
            .infer(
                &InferenceBatch {
                    model: "synthetic",
                    model_version: "v1",
                    items: &items,
                },
                Some(2),
                timeout,
            )
            .unwrap()
    }
}

fn result(item: &str) -> Value {
    json!({"model_version":"v1","items":[{"item_id":item,"output":{"vector":[0,1]}}]})
}

#[test]
fn routes_reordered_replies_and_discards_revoked_unknown_and_duplicate_ids() {
    let mut peer = Peer::new();
    let first = peer.infer("first", SECOND);
    let second = peer.infer("second", SECOND);
    let revoked = peer.infer("revoked", SECOND);
    for expected in [first.id(), second.id(), revoked.id()] {
        let frame = peer.request();
        assert_eq!(frame["id"], expected);
        assert_eq!(frame["params"]["items"][0]["input_ref"], "tmp9");
    }
    peer.transport.cancel(revoked.id());
    peer.reply(revoked.id(), result("revoked"));
    peer.reply("unknown", result("first"));
    peer.reply(second.id(), result("second"));
    peer.reply(second.id(), result("first"));
    peer.reply(first.id(), result("first"));
    assert_eq!(revoked.wait(), Err(WorkerError::Cancelled));
    assert!(first.wait().unwrap().contains_key("first"));
    assert!(second.wait().unwrap().contains_key("second"));
}

#[test]
fn addressed_invalid_envelope_fails_only_its_request() {
    let mut peer = Peer::new();
    let invalid = peer.infer("i", SECOND);
    let valid = peer.infer("v", SECOND);
    writeln!(peer.replies, "unaddressable").unwrap();
    writeln!(
        peer.replies,
        "{}",
        json!({"id":invalid.id(),"version":1,"result":result("i"),"error":null})
    )
    .unwrap();
    peer.reply(valid.id(), result("v"));
    assert_eq!(invalid.wait(), Err(WorkerError::InvalidReply));
    assert!(valid.wait().is_ok());
}

#[test]
fn partial_item_failure_preserves_success_and_remote_correlation() {
    let mut peer = Peer::new();
    let items = [
        InferenceItem {
            item_id: "good",
            input: InferenceInput::InputRef("tmp1"),
        },
        InferenceItem {
            item_id: "bad",
            input: InferenceInput::InputRef("tmp2"),
        },
    ];
    let job = peer
        .transport
        .infer(
            &InferenceBatch {
                model: "m",
                model_version: "v1",
                items: &items,
            },
            Some(2),
            SECOND,
        )
        .unwrap();
    let error = serde_json::to_value(crate::PublicError::from_code("GPU_MEMORY")).unwrap();
    peer.reply(
        job.id(),
        json!({"model_version":"v1","items":[
            {"item_id":"bad","error":error},{"item_id":"good","output":{"vector":[0,1]}}
        ]}),
    );
    let outputs = job.wait().unwrap();
    assert_eq!(
        outputs["bad"].as_ref().unwrap_err().correlation_id,
        error["correlation_id"]
    );
    assert!(outputs["good"].is_ok());
}

#[test]
fn expires_sent_job_and_rejects_stale_item_or_revision_or_dimension() {
    let mut peer = Peer::new();
    let stale = peer.infer("old", Duration::from_millis(100));
    // Capture the ID from the ticket; the writer may legitimately skip an expired job.
    let id = stale.id().to_owned();
    assert_eq!(stale.wait(), Err(WorkerError::TimedOut));
    peer.reply(&id, result("old"));
    for body in [
        result("other"),
        json!({"model_version":"old","items":[]}),
        json!({"model_version":"v1","items":[]}),
        json!({"model_version":"v1","items":[{"item_id":"i","output":{"vector":[0]}}]}),
        json!({"model_version":"v1","items":[{"item_id":"i","output":{"vector":[0,1]}},{"item_id":"i","output":{"vector":[0,1]}}]}),
    ] {
        let job = peer.infer("i", SECOND);
        peer.reply(job.id(), body);
        assert_eq!(job.wait(), Err(WorkerError::InvalidReply));
    }
}

#[test]
fn truncated_and_oversized_frames_or_eof_wake_every_outstanding_job() {
    for frame in [Vec::new(), b"{}".to_vec(), vec![b'x'; MAX_FRAME]] {
        let mut peer = Peer::new();
        let first = peer.infer("first", SECOND);
        let second = peer.infer("second", SECOND);
        peer.replies.write_all(&frame).unwrap();
        drop(peer.replies);
        assert_eq!(first.wait(), Err(WorkerError::Closed));
        assert_eq!(second.wait(), Err(WorkerError::Closed));
    }
}

#[test]
fn exactly_64_kib_includes_newline_in_both_directions() {
    let mut peer = Peer::new();
    let submit = |transport: &Transport, text: &str| {
        let items = [InferenceItem {
            item_id: "i",
            input: InferenceInput::Text(text),
        }];
        transport.infer(
            &InferenceBatch {
                model: "m",
                model_version: "v",
                items: &items,
            },
            None,
            SECOND,
        )
    };
    let probe = submit(&peer.transport, "").unwrap();
    let initial = peer.request();
    let overhead = serde_json::to_vec(&initial).unwrap().len() + 1;
    drop(probe);
    let text = "a".repeat(MAX_FRAME - overhead);
    let job = submit(&peer.transport, &text).unwrap();
    assert_eq!(peer.request()["params"]["items"][0]["text"], text);
    assert!(matches!(
        submit(&peer.transport, &(text + "a")),
        Err(WorkerError::InvalidRequest)
    ));
    let mut reply = serde_json::to_vec(&json!({"version":1,"id":job.id(),"result":{"model_version":"v","items":[{"item_id":"i","output":{}}]}})).unwrap();
    reply.resize(MAX_FRAME - 1, b' ');
    reply.push(b'\n');
    peer.replies.write_all(&reply).unwrap();
    assert!(job.wait().unwrap()["i"].is_ok());
}

#[test]
fn rejects_paths_in_every_reference_field_before_writing() {
    let peer = Peer::new();
    for path in [
        r"C:\Synthetic\fixture.png",
        r"\\synthetic\share",
        "../fixture",
        "/synthetic",
    ] {
        let inputs = [InferenceItem {
            item_id: "i",
            input: InferenceInput::InputRef(path),
        }];
        let batch = InferenceBatch {
            model: "m",
            model_version: "v",
            items: &inputs,
        };
        assert!(matches!(
            peer.transport.infer(&batch, None, SECOND),
            Err(WorkerError::InvalidRequest)
        ));
    }
}

#[test]
fn handshake_requires_v1_and_well_formed_capabilities() {
    for (caps, error) in [
        (
            json!({"versions":[2],"models":[],"devices":[]}),
            WorkerError::VersionMismatch,
        ),
        (
            json!({"versions":[1],"models":[{"model":"bad/path","model_version":"v"}],"devices":[]}),
            WorkerError::InvalidReply,
        ),
    ] {
        let mut peer = Peer::new();
        thread::scope(|scope| {
            let session = &peer.transport;
            let handshake = scope.spawn(|| session.negotiate(Duration::from_secs(15)));
            let mut line = String::new();
            peer.requests.read_line(&mut line).unwrap();
            let req: Value = serde_json::from_str(&line).unwrap();
            writeln!(
                peer.replies,
                "{}",
                json!({"version":1,"id":req["id"],"result":caps})
            )
            .unwrap();
            assert_eq!(handshake.join().unwrap().unwrap_err(), error);
        });
    }
}
