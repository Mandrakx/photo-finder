use super::protocol::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Cursor, Read, Write};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use uuid::Uuid;

const MAX_PENDING: usize = 64;
type Response = Result<Value, WorkerError>;
type Registry = Arc<Mutex<Option<HashMap<String, Pending>>>>;

struct Pending {
    deadline: Instant,
    reply: mpsc::Sender<Response>,
}

fn close(registry: &Registry) {
    // Dropping every sender wakes all remaining jobs, including the handshake.
    registry.lock().unwrap().take();
}

fn cancel(registry: &Registry, id: &str) {
    if let Some(p) = registry
        .lock()
        .unwrap()
        .as_mut()
        .and_then(|jobs| jobs.remove(id))
    {
        let _ = p.reply.send(Err(WorkerError::Cancelled));
    }
}

struct Ticket {
    id: String,
    registry: Registry,
    deadline: Instant,
    reply: mpsc::Receiver<Response>,
}

impl Ticket {
    fn wait(self) -> Response {
        self.reply
            .recv_timeout(self.deadline.saturating_duration_since(Instant::now()))
            .map_err(|e| match e {
                mpsc::RecvTimeoutError::Disconnected => WorkerError::Closed,
                mpsc::RecvTimeoutError::Timeout => WorkerError::TimedOut,
            })?
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        cancel(&self.registry, &self.id);
    }
}

/// Dropping this handle revokes its correlation ID. Late outputs are discarded.
pub struct WorkerRequest {
    ticket: Ticket,
    expected: Expected,
}

impl WorkerRequest {
    pub fn id(&self) -> &str {
        &self.ticket.id
    }
    pub fn wait(self) -> Result<InferenceResults, WorkerError> {
        self.wait_items()?
            .into_iter()
            .map(|(id, item)| match item {
                Ok(value) => Ok((id, Ok(value))),
                Err(WorkerError::Remote(error)) => Ok((id, Err(error))),
                Err(error) => Err(error),
            })
            .collect()
    }

    pub(super) fn wait_items(self) -> Result<ItemReplies, WorkerError> {
        self.expected.check(self.ticket.wait()?)
    }
}

struct Frame {
    id: String,
    bytes: Vec<u8>,
}

pub(super) struct Transport {
    registry: Registry,
    writer: mpsc::SyncSender<Frame>,
}

impl Drop for Transport {
    fn drop(&mut self) {
        close(&self.registry);
    }
}

impl Transport {
    pub(super) fn open(
        mut input: impl Write + Send + 'static,
        output: impl Read + Send + 'static,
        preview: Vec<u8>,
    ) -> io::Result<Self> {
        let registry = Arc::new(Mutex::new(Some(HashMap::new())));
        let (writer, frames) = mpsc::sync_channel(MAX_PENDING);
        let write_jobs = Arc::clone(&registry);
        thread::Builder::new()
            .name("worker-stdin".into())
            .spawn(move || {
                if input.write_all(&preview).is_ok() {
                    drop(preview);
                    write_frames(input, frames, &write_jobs);
                }
                close(&write_jobs);
            })?;
        let read_jobs = Arc::clone(&registry);
        thread::Builder::new()
            .name("worker-stdout".into())
            .spawn(move || {
                read_frames(output, &read_jobs);
                close(&read_jobs);
            })?;
        Ok(Self { registry, writer })
    }

    fn send(
        &self,
        method: &str,
        params: impl Serialize,
        timeout: Duration,
    ) -> Result<Ticket, WorkerError> {
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or(WorkerError::InvalidRequest)?;
        let id = Uuid::new_v4().simple().to_string();
        #[derive(Serialize)]
        struct Request<'a, T> {
            version: u8,
            id: &'a str,
            method: &'a str,
            params: T,
        }
        // A bounded writer stops serializing at the frame limit, including JSON escaping.
        let mut bytes = vec![0; MAX_FRAME];
        let mut cursor = Cursor::new(&mut bytes[..]);
        serde_json::to_writer(
            &mut cursor,
            &Request {
                version: 1,
                id: &id,
                method,
                params,
            },
        )
        .map_err(|_| WorkerError::InvalidRequest)?;
        cursor
            .write_all(b"\n")
            .map_err(|_| WorkerError::InvalidRequest)?;
        let len = cursor.position() as usize;
        bytes.truncate(len);
        let mut lock = self.registry.lock().unwrap();
        let jobs = lock.as_mut().ok_or(WorkerError::Closed)?;
        let now = Instant::now();
        if deadline <= now {
            return Err(WorkerError::TimedOut);
        }
        jobs.retain(|_, p| {
            if p.deadline > now {
                return true;
            }
            let _ = p.reply.send(Err(WorkerError::TimedOut));
            false
        });
        if jobs.len() >= MAX_PENDING || jobs.contains_key(&id) {
            return Err(WorkerError::Busy);
        }
        let (send_reply, reply) = mpsc::channel();
        self.writer
            .try_send(Frame {
                id: id.clone(),
                bytes,
            })
            .map_err(|e| match e {
                mpsc::TrySendError::Full(_) => WorkerError::Busy,
                mpsc::TrySendError::Disconnected(_) => WorkerError::Closed,
            })?;
        jobs.insert(
            id.clone(),
            Pending {
                deadline,
                reply: send_reply,
            },
        );
        Ok(Ticket {
            id,
            deadline,
            registry: self.registry.clone(),
            reply,
        })
    }

    pub(super) fn negotiate(&self, timeout: Duration) -> Result<Capabilities, WorkerError> {
        Capabilities::negotiate(self.send("hello", serde_json::json!({}), timeout)?.wait()?)
    }

    pub(super) fn infer(
        &self,
        batch: &InferenceBatch<'_>,
        dimension: Option<usize>,
        timeout: Duration,
    ) -> Result<WorkerRequest, WorkerError> {
        let expected = Expected::new(batch, dimension)?;
        let ticket = self.send("infer", batch, timeout)?;
        Ok(WorkerRequest { ticket, expected })
    }

    pub(super) fn cancel(&self, id: &str) {
        cancel(&self.registry, id);
    }
}

fn write_frames(mut input: impl Write, frames: mpsc::Receiver<Frame>, registry: &Registry) {
    for frame in frames {
        {
            let jobs = registry.lock().unwrap();
            let Some(jobs) = jobs.as_ref() else { break };
            if jobs
                .get(&frame.id)
                .is_none_or(|p| p.deadline <= Instant::now())
            {
                continue;
            }
        }
        if input
            .write_all(&frame.bytes)
            .and_then(|()| input.flush())
            .is_err()
        {
            break;
        }
    }
}

// Only populated by the SFace volume qualification, keyed by its catalogue IDs.
#[cfg(test)]
pub(crate) static SFACE_TEST_FRAMES: std::sync::LazyLock<Mutex<HashMap<String, Vec<usize>>>> =
    std::sync::LazyLock::new(Mutex::default);

fn read_frames(output: impl Read, registry: &Registry) {
    let mut reader = BufReader::new(output);
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        // Take limits allocation even if the worker never writes a newline.
        if reader
            .by_ref()
            .take(MAX_FRAME as u64)
            .read_until(b'\n', &mut bytes)
            .is_err()
            || !bytes.ends_with(b"\n")
        {
            break;
        }
        #[derive(Deserialize)]
        struct Header {
            id: String,
        }
        let Ok(header) = serde_json::from_slice::<Header>(&bytes) else {
            // A complete, unaddressable line cannot complete any pending job.
            continue;
        };
        let mut lock = registry.lock().unwrap();
        let Some(jobs) = lock.as_mut() else { break };
        if let Some(job) = jobs.remove(&header.id) {
            let value = if Instant::now() >= job.deadline {
                Err(WorkerError::TimedOut)
            } else {
                serde_json::from_slice::<Envelope>(&bytes)
                    .map_err(|_| WorkerError::InvalidReply)
                    .and_then(Envelope::unpack)
            };
            #[cfg(test)]
            if let Ok(result) = &value {
                if let Some(id) = result.pointer("/items/0/item_id").and_then(Value::as_str) {
                    if let Some(sizes) = SFACE_TEST_FRAMES.lock().unwrap().get_mut(id) {
                        sizes.push(bytes.len());
                    }
                }
            }
            let _ = job.reply.send(value);
        }
    }
}

#[cfg(test)]
mod tests;
