use crate::{control::Control, worker::Bus};
use dualfusion_ipc::{
    IpcEnvelope, IpcEvent, IpcRequest, IpcResponse, MAX_LINE_BYTES, Topic, decode_line, encode_line,
};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    fs, io,
    os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, atomic::Ordering},
    time::Duration,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{UnixListener, UnixStream},
    sync::{Semaphore, broadcast, mpsc},
    time::{Instant, MissedTickBehavior},
};

pub struct Socket {
    listener: UnixListener,
    path: PathBuf,
    identity: (u64, u64),
}

fn identity(path: &Path) -> io::Result<(u64, u64)> {
    let meta = fs::symlink_metadata(path)?;
    // SAFETY: geteuid takes no arguments.
    if !meta.file_type().is_socket() || meta.uid() != unsafe { libc::geteuid() } {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "refusing to replace a foreign path",
        ));
    }
    Ok((meta.dev(), meta.ino()))
}
impl Socket {
    pub async fn bind(path: PathBuf) -> io::Result<Self> {
        if path.try_exists()? {
            let old = identity(&path)?;
            match UnixStream::connect(&path).await {
                Err(e)
                    if e.kind() == io::ErrorKind::ConnectionRefused && identity(&path)? == old =>
                {
                    fs::remove_file(&path)?
                }
                Err(e) => return Err(e),
                Ok(_) => return Err(io::ErrorKind::AddrInUse.into()),
            }
        }
        let listener = UnixListener::bind(&path)?;
        let socket = Self {
            listener,
            identity: identity(&path)?,
            path,
        };
        fs::set_permissions(&socket.path, fs::Permissions::from_mode(0o600))?;
        Ok(socket)
    }

    pub async fn serve(&self, control: Control) -> io::Result<()> {
        let hub = Rc::new(RefCell::new(control));
        let slots = Arc::new(Semaphore::new(64));
        let mut collect = tokio::time::interval(Duration::from_millis(5));
        collect.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _=collect.tick()=>hub.borrow_mut().drain(),
                result=self.listener.accept()=>{
                    let (stream,_)=result?;
                    // SAFETY: geteuid takes no arguments.
                    if stream.peer_cred()?.uid()!=unsafe{libc::geteuid()} {continue;}
                    if let Ok(permit)=slots.clone().try_acquire_owned(){
                        let hub=hub.clone();
                        tokio::task::spawn_local(async move {
                            let _permit=permit;
                            let _=client(stream,hub).await;
                        });
                    }
                }
            }
        }
    }
}
impl Drop for Socket {
    fn drop(&mut self) {
        if identity(&self.path).ok() == Some(self.identity) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

struct Subscriptions {
    bus: Arc<Bus>,
    topics: Vec<Topic>,
    rates: [Duration; 4],
    next: [Instant; 4],
}
impl Subscriptions {
    fn new(bus: Arc<Bus>) -> Self {
        Self {
            bus,
            topics: vec![],
            rates: [Duration::ZERO; 4],
            next: [Instant::now(); 4],
        }
    }
    fn set(&mut self, topics: Vec<Topic>, hz: u16) {
        let old = self.topics.contains(&Topic::OpsLog);
        let new = topics.contains(&Topic::OpsLog);
        if new && !old {
            self.bus.log_clients.fetch_add(1, Ordering::Relaxed);
        }
        if old && !new {
            self.bus.log_clients.fetch_sub(1, Ordering::Relaxed);
        }
        self.topics = topics;
        self.rates = [
            Duration::from_millis(250),
            Duration::from_millis(16),
            Duration::from_secs_f64(1.0 / f64::from(hz.clamp(1, 250))),
            Duration::from_millis(250),
        ];
        self.next = [Instant::now(); 4];
    }
}
impl Drop for Subscriptions {
    fn drop(&mut self) {
        if self.topics.contains(&Topic::OpsLog) {
            self.bus.log_clients.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

type Hub = Rc<RefCell<Control>>;
type Outbox = mpsc::Sender<Vec<u8>>;

fn send<T: serde::Serialize>(tx: &Outbox, value: &T) -> io::Result<()> {
    let data = encode_line(value)?;
    // Disconnect rather than letting an arbitrarily slow subscriber pin memory.
    tx.try_send(data)
        .map_err(|_| io::ErrorKind::WouldBlock.into())
}
fn request(hub: &Hub, subs: &mut Subscriptions, line: &[u8]) -> Value {
    let mut id = 0;
    let result = (|| -> Result<Value, String> {
        let data: Value = decode_line(line).map_err(|e| e.to_string())?;
        id = data["id"].as_u64().ok_or("missing numeric id")?;
        if data.get("version").is_some_and(|v| v != "v1") {
            return Err("unsupported protocol".into());
        }
        if data["op"] == "subscribe" {
            let env: IpcEnvelope = decode_line(line).map_err(|e| e.to_string())?;
            if let IpcRequest::Subscribe {
                topics,
                telemetry_hz,
            } = env.request
            {
                if topics.len() > 16 {
                    return Err("too many topics".into());
                }
                subs.set(topics, telemetry_hz);
                return Ok(json!(IpcResponse::Ok { id }));
            }
        }
        hub.borrow_mut().request(id, data)
    })();
    result.unwrap_or_else(|message| {
        json!(IpcResponse::Error {
            id,
            code: "request".into(),
            message
        })
    })
}

async fn client(stream: UnixStream, hub: Hub) -> io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let (tx, mut rx) = mpsc::channel::<Vec<u8>>(256);
    let write = async move {
        while let Some(data) = rx.recv().await {
            writer.write_all(&data).await?;
        }
        Ok(())
    };
    let read = async move {
        let mut input = BufReader::new(reader);
        let mut line = Vec::new();
        let mut subs = Subscriptions::new(hub.borrow().bus.clone());
        let mut logs = hub.borrow().logs.subscribe();
        let mut tick = tokio::time::interval(Duration::from_millis(4));
        tick.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                result = input.fill_buf() => {
                    let buf = result?;
                    if buf.is_empty() {
                        return Ok::<(),io::Error>(());
                    }
                    let n = buf.iter().position(|b| *b == b'\n').map_or(buf.len(), |i| i + 1);
                    if n > MAX_LINE_BYTES - line.len() {
                        return Err(io::ErrorKind::InvalidData.into());
                    }
                    line.extend_from_slice(&buf[..n]);
                    input.consume(n);
                    if line.last() == Some(&b'\n') {
                        let logging = subs.topics.contains(&Topic::OpsLog);
                        let reply = request(&hub, &mut subs, &line);
                        if !logging && subs.topics.contains(&Topic::OpsLog) {
                            logs = logs.resubscribe();
                        }
                        send(&tx, &reply)?;
                        line.clear();
                    }
                }
                _ = tick.tick(), if !subs.topics.is_empty() => {
                    let now = Instant::now();
                    let topics = [Topic::State, Topic::Radial, Topic::Telemetry, Topic::BtDebug];
                    for (i, topic) in topics.into_iter().enumerate() {
                        if now >= subs.next[i] && subs.topics.contains(&topic) {
                            let control = hub.borrow();
                            if let Some(event) = control.event(topic) {
                                if topic == Topic::State {
                                    let mut state = json!(event);
                                    control.add_control_meta(&mut state["data"]);
                                    send(&tx, &state)?;
                                } else {
                                    send(&tx, &event)?;
                                }
                            }
                            subs.next[i] = now + subs.rates[i];
                        }
                    }
                }
                result = logs.recv(), if subs.topics.contains(&Topic::OpsLog) => {
                    match result {
                        Ok(frame) => send(&tx, &IpcEvent::OpsLog(frame.to_ipc()))?,
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(_) => return Ok(()),
                    }
                }
            }
        }
    };
    tokio::pin!(write);
    tokio::select! {
        result=read=>{
            result?;
            // A client may half-close after its final request. Drain queued
            // replies before dropping our write half, with a bounded timeout.
            tokio::time::timeout(Duration::from_secs(2),write).await?
        }
        result=&mut write=>result,
    }
}
