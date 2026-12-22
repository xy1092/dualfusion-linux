//! Event-driven foreground selection. No process-list polling or niri subprocess.
use crate::traits::ForegroundMonitor;
use dualfusion_ipc::{ForegroundAppInfo as App, ForegroundSource as Source};
use serde_json::Value;
use std::{
    collections::HashMap,
    env,
    ffi::CString,
    fs::{self, File},
    io::{self, Read},
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::fs::MetadataExt,
    },
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, unix::AsyncFd},
    net::UnixStream,
    sync::watch,
};

#[derive(Default)]
struct Niri {
    windows: HashMap<u64, App>,
    focused: Option<u64>,
}
impl Niri {
    fn window(&mut self, w: &Value) {
        let Some(id) = w["id"].as_u64() else {
            return;
        };
        let app = w["app_id"].as_str().unwrap_or_default();
        let title = w["title"].as_str().unwrap_or(app);
        self.windows.insert(
            id,
            App {
                source: Source::Niri,
                app_id: app.to_owned(),
                title: title.to_owned(),
                pid: w["pid"].as_u64().and_then(|p| p.try_into().ok()),
            },
        );
        if w["is_focused"] == true {
            self.focused = Some(id);
        }
    }

    fn event(&mut self, line: &str) -> Option<Option<App>> {
        let msg: Value = serde_json::from_str(line).ok()?;
        if let Some(windows) = msg["WindowsChanged"]["windows"].as_array() {
            self.windows.clear();
            self.focused = None;
            for w in windows {
                self.window(w);
            }
        } else if let Some(focus) = msg.get("WindowFocusChanged") {
            self.focused = focus.get("id")?.as_u64();
        } else if let Some(update) = msg.get("WindowOpenedOrChanged") {
            self.window(&update["window"]);
        } else {
            let closed = msg.get("WindowClosed")?;
            let id = closed["id"].as_u64()?;
            self.windows.remove(&id);
            if self.focused == Some(id) {
                self.focused = None;
            }
        }
        Some(self.focused.and_then(|id| self.windows.get(&id).cloned()))
    }
}

type Desktop = (Option<App>, Vec<App>);

async fn stream(socket: &Path, tx: &watch::Sender<Desktop>) -> io::Result<()> {
    let mut client = UnixStream::connect(socket).await?;
    client.write_all(b"\"EventStream\"\n").await?;
    let mut reader = BufReader::new(client).lines();
    let mut state = Niri::default();
    while let Some(line) = reader.next_line().await? {
        if let Some(focus) = state.event(&line) {
            let desktop = (focus, state.windows.values().cloned().collect());
            if *tx.borrow() != desktop {
                tx.send_replace(desktop);
            }
        }
    }
    Ok(())
}

fn app_id(bytes: &[u8]) -> Option<u32> {
    let s = std::str::from_utf8(bytes).ok()?;
    if s.is_empty() || !s.bytes().all(|v| v.is_ascii_digit()) {
        return None;
    }
    s.parse::<u32>().ok().filter(|v| *v != 0)
}
fn steam_id(cmd: &[u8], environment: &[u8]) -> Option<u32> {
    for key in [b"SteamAppId=".as_slice(), b"STEAM_COMPAT_APP_ID="] {
        if let Some(id) = environment
            .split(|&v| v == 0)
            .filter_map(|item| item.strip_prefix(key))
            .find_map(app_id)
        {
            return Some(id);
        }
    }
    let mut launch = false;
    for arg in cmd.split(|b| *b == 0 || b.is_ascii_whitespace()) {
        if arg == b"SteamLaunch" {
            launch = true;
        }
        if launch && let Some(id) = arg.strip_prefix(b"AppId=").and_then(app_id) {
            return Some(id);
        }
    }
    None
}

fn bounded(path: PathBuf) -> Vec<u8> {
    let mut bytes = Vec::new();
    if let Ok(file) = File::open(path) {
        let _ = file.take(256 * 1024).read_to_end(&mut bytes);
    }
    bytes
}

fn applications() -> Vec<App> {
    // Only our own UID. Never retain or log command lines or environments.
    // The newest graphical process is a heuristic, not a claim of window focus.
    let mut apps = Vec::new();
    // SAFETY: geteuid has no preconditions.
    let uid = unsafe { libc::geteuid() };
    let Ok(entries) = fs::read_dir("/proc") else {
        return apps;
    };
    let mut order = Vec::new();
    for entry in entries.flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if pid == std::process::id() || !entry.metadata().is_ok_and(|m| m.uid() == uid) {
            continue;
        }
        let dir = entry.path();
        let Ok(name) = fs::read_to_string(dir.join("comm")) else {
            continue;
        };
        let name = name.trim();
        if matches!(
            name,
            "dualfusionctl" | "dualfusiond" | "steamwebhelper" | "steam" | "wineserver"
        ) {
            continue;
        }
        let env = bounded(dir.join("environ"));
        let id = steam_id(&bounded(dir.join("cmdline")), &env);
        let graphical = env
            .split(|&v| v == 0)
            .any(|item| item.starts_with(b"WAYLAND_DISPLAY=") || item.starts_with(b"DISPLAY="));
        if id.is_none() && !graphical {
            continue;
        }
        let started = fs::read_to_string(dir.join("stat"))
            .ok()
            .and_then(|s| {
                s.rsplit_once(')')?
                    .1
                    .split_ascii_whitespace()
                    .nth(19)?
                    .parse::<u64>()
                    .ok()
            })
            .unwrap_or_default();
        let (source, app_id) = if let Some(id) = id {
            (Source::Steam, format!("steam:{id}"))
        } else {
            (Source::Proc, name.to_owned())
        };
        order.push((
            started,
            App {
                source,
                app_id,
                title: name.to_owned(),
                pid: Some(pid),
            },
        ));
    }
    order.sort_by_key(|(start, app)| {
        std::cmp::Reverse((app.source == Source::Steam, *start, app.pid))
    });
    apps.extend(order.into_iter().map(|(_, app)| app));
    apps
}

fn owned(fd: i32) -> io::Result<File> {
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: caller passed a new descriptor returned by a creation syscall.
    Ok(unsafe { File::from_raw_fd(fd) })
}

// Optional Linux process connector, filtered to exec/exit. Unprivileged
// desktops commonly deny CN_PROC. No elevation: also watch Steam lifecycle
// logs and user systemd scope creation, and subscribe to the active pidfd.
fn connector() -> io::Result<AsyncFd<File>> {
    // SAFETY: Linux socket arguments and a zero-initialized sockaddr_nl.
    let file = owned(unsafe {
        libc::socket(
            libc::AF_NETLINK,
            libc::SOCK_DGRAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK,
            libc::NETLINK_CONNECTOR,
        )
    })?;
    let mut addr: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
    addr.nl_family = libc::AF_NETLINK as _;
    addr.nl_groups = 1;
    let fd = file.as_raw_fd();
    let len = std::mem::size_of_val(&addr) as libc::socklen_t;
    // SAFETY: address is a valid initialized netlink socket address.
    if unsafe { libc::bind(fd, std::ptr::from_ref(&addr).cast(), len) } < 0 {
        return Err(io::Error::last_os_error());
    }
    // struct nlmsghdr + cn_msg (CN_IDX_PROC, CN_VAL_PROC) + proc_input.
    let mut message = [0u8; 44];
    message[0..4].copy_from_slice(&44u32.to_ne_bytes());
    message[4..6].copy_from_slice(&(libc::NLMSG_DONE as u16).to_ne_bytes());
    message[12..16].copy_from_slice(&std::process::id().to_ne_bytes());
    for i in [16, 20, 36] {
        message[i..i + 4].copy_from_slice(&1u32.to_ne_bytes());
    }
    message[32..34].copy_from_slice(&8u16.to_ne_bytes());
    message[40..].copy_from_slice(&0x8000_0002u32.to_ne_bytes());
    addr.nl_groups = 0;
    // SAFETY: send one complete message to the kernel, pid 0.
    let n = unsafe {
        libc::sendto(
            fd,
            message.as_ptr().cast(),
            message.len(),
            0,
            std::ptr::from_ref(&addr).cast(),
            len,
        )
    };
    if n < 0 {
        return Err(io::Error::last_os_error());
    }
    register(file)
}
fn register(file: File) -> io::Result<AsyncFd<File>> {
    // SAFETY: the File is moved, not duplicated or replaced. Its descriptor
    // stays open and stable until the AsyncFd is dropped.
    unsafe { AsyncFd::register(file).map_err(Into::into) }
}
fn desktop_events() -> io::Result<AsyncFd<File>> {
    // SAFETY: inotify_init1 returns a new fd.
    let file = owned(unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) })?;
    let mut paths = Vec::new();
    if let Some(home) = env::var_os("HOME") {
        for sub in [
            ".steam/steam/logs",
            ".local/share/Steam/logs",
            ".var/app/com.valvesoftware.Steam/data/Steam/logs",
        ] {
            paths.push(Path::new(&home).join(sub));
        }
    }
    if let Some(dir) = env::var_os("XDG_RUNTIME_DIR") {
        paths.push(Path::new(&dir).join("systemd/transient"));
    }
    if let Ok(cgroup) = fs::read_to_string("/proc/self/cgroup")
        && let Some(relative) = cgroup.lines().find_map(|s| s.strip_prefix("0::/"))
        && let Some(slice) = Path::new(relative)
            .ancestors()
            .find(|p| p.ends_with("app.slice"))
    {
        paths.push(Path::new("/sys/fs/cgroup").join(slice));
    }
    for p in paths {
        if let Ok(path) = CString::new(p.as_os_str().as_encoded_bytes()) {
            // SAFETY: watch is optional; the NUL-terminated string lives through the call.
            unsafe {
                libc::inotify_add_watch(
                    file.as_raw_fd(),
                    path.as_ptr(),
                    libc::IN_CREATE | libc::IN_DELETE | libc::IN_MODIFY | libc::IN_MOVED_TO,
                );
            }
        }
    }
    register(file)
}

async fn wait_events(source: &Option<AsyncFd<File>>, netlink: bool) -> io::Result<()> {
    let Some(source) = source else {
        return std::future::pending().await;
    };
    let mut buf = [0; 8192];
    loop {
        let mut guard = source.readable().await?;
        if let Ok(result) = guard.try_io(|f| f.get_ref().read(&mut buf)) {
            let n = result?;
            if n == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            if netlink {
                if n >= 40
                    && matches!(
                        u32::from_ne_bytes(buf[36..40].try_into().unwrap()),
                        2 | 0x8000_0000
                    )
                {
                    return Ok(());
                }
            } else if interesting(&buf[..n]) {
                return Ok(());
            }
        }
    }
}
fn interesting(mut buf: &[u8]) -> bool {
    while buf.len() >= 16 {
        let size = u32::from_ne_bytes(buf[12..16].try_into().unwrap()) as usize;
        let Some(name) = buf.get(16..16 + size) else {
            break;
        };
        let file = name.split(|&v| v == 0).next().unwrap_or_default();
        if file == b"gameprocess_log.txt"
            || file.ends_with(b".scope")
            || file.ends_with(b".service")
        {
            return true;
        }
        buf = &buf[16 + size..];
    }
    false
}
async fn exit_event(pid: Option<u32>) {
    if let Some(pid) = pid {
        // SAFETY: pidfd_open with flags=0 takes no pointers.
        let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
        if let Ok(source) = owned(fd as i32).and_then(register)
            && let Ok(guard) = source.readable().await
        {
            drop(guard);
            return;
        }
    }
    std::future::pending().await
}

pub struct Monitors {
    niri: watch::Receiver<Desktop>,
    processes: watch::Receiver<Vec<App>>,
}
impl Monitors {
    pub fn start() -> Self {
        let (focus, niri) = watch::channel(Desktop::default());
        if let Some(path) = env::var_os("NIRI_SOCKET") {
            tokio::spawn(async move {
                loop {
                    let _ = stream(Path::new(&path), &focus).await;
                    focus.send_replace(Desktop::default());
                    if focus.is_closed() {
                        break;
                    }
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            });
        }
        let (tx, processes) = watch::channel(Vec::new());
        tokio::spawn(async move {
            let mut cn = connector().ok();
            let mut files = desktop_events().ok();
            loop {
                let Ok(apps) = tokio::task::spawn_blocking(applications).await else {
                    break;
                };
                let pid = apps.first().and_then(|a| a.pid);
                if *tx.borrow() != apps {
                    tx.send_replace(apps);
                }
                tokio::select! {
                    _ = tx.closed() => break,
                    _ = exit_event(pid) => {},
                    result = wait_events(&cn,true) => if result.is_err(){cn=None;},
                    result = wait_events(&files,false) => if result.is_err(){files=None;},
                }
                // Coalesce the whole exec/exit burst, not one scan per queued
                // datagram. The next snapshot accounts for all drained events.
                tokio::time::sleep(Duration::from_millis(150)).await;
                let mut discard = [0; 8192];
                for source in [&cn, &files].into_iter().flatten() {
                    for _ in 0..256 {
                        if !matches!(source.get_ref().read(&mut discard),Ok(n) if n>0) {
                            break;
                        }
                    }
                }
            }
        });
        Self { niri, processes }
    }
}
impl ForegroundMonitor for Monitors {
    fn current(&self) -> Option<App> {
        // Keep the actual focused window, even if multiple Niri windows
        // share a Steam PID. Control joins it with the process snapshot.
        self.niri
            .borrow()
            .0
            .clone()
            .or_else(|| self.processes.borrow().first().cloned())
    }
    fn changes(&mut self) -> Option<Vec<App>> {
        let changed = self.niri.has_changed().unwrap_or(false)
            || self.processes.has_changed().unwrap_or(false);
        if !changed {
            return None;
        }
        let mut apps = self.processes.borrow_and_update().clone();
        apps.extend_from_slice(&self.niri.borrow_and_update().1);
        Some(apps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn real_socket_event_stream_handshake() {
        let path = env::temp_dir().join(format!("df-niri-{}.sock", std::process::id()));
        let listener = tokio::net::UnixListener::bind(&path).unwrap();
        let (tx, mut rx) = watch::channel(Desktop::default());
        let peer = async {
            let (mut client, _) = listener.accept().await.unwrap();
            let mut line = String::new();
            BufReader::new(&mut client)
                .read_line(&mut line)
                .await
                .unwrap();
            assert_eq!(line, "\"EventStream\"\n");
            client.write_all(b"{\"Ok\":\"Handled\"}\n{\"WindowsChanged\":{\"windows\":[{\"id\":1,\"app_id\":\"demo\",\"is_focused\":true}]}}\n").await.unwrap();
            rx.changed().await.unwrap();
            assert_eq!(rx.borrow().0.as_ref().unwrap().app_id, "demo");
        };
        tokio::time::timeout(Duration::from_secs(3), async {
            let (_, result) = tokio::join!(peer, stream(&path, &tx));
            result.unwrap();
        })
        .await
        .unwrap();
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn niri_focus_cache_replacement_and_removal() {
        let mut n = Niri::default();
        assert!(n.event(r#"{"Ok":"Handled"}"#).is_none());
        assert!(n.event("not JSON").is_none());
        let initial=n.event(r#"{"WindowsChanged":{"windows":[{"id":5,"title":"Menu","app_id":"shell","pid":123,"is_focused":true},{"id":7,"app_id":"game","title":"Game","pid":42}]}}"#).unwrap().unwrap();
        assert_eq!((initial.app_id.as_str(), initial.pid), ("shell", Some(123)));
        let game = n
            .event(r#"{"WindowFocusChanged":{"id":7}}"#)
            .unwrap()
            .unwrap();
        assert_eq!(
            (game.source, game.app_id.as_str(), game.pid),
            (Source::Niri, "game", Some(42))
        );
        assert_eq!(
            n.event(
                r#"{"WindowOpenedOrChanged":{"window":{"id":7,"title":"更新","app_id":"game"}}}"#
            )
            .unwrap()
            .unwrap()
            .title,
            "更新"
        );
        assert_eq!(n.event(r#"{"WindowClosed":{"id":7}}"#), Some(None));
        assert_eq!(n.event(r#"{"WindowFocusChanged":{"id":null}}"#), Some(None));
        assert_eq!(n.event(r#"{"WindowsChanged":{"windows":[]}}"#), Some(None));
    }
    #[test]
    fn steam_process_does_not_replace_the_focused_niri_window() {
        let window = App {
            source: Source::Niri,
            app_id: "game.window".into(),
            title: "Play".into(),
            pid: Some(42),
        };
        let sibling = App {
            app_id: "launcher".into(),
            ..window.clone()
        };
        let steam = App {
            source: Source::Steam,
            app_id: "steam:123".into(),
            ..window.clone()
        };
        let (_desktop, niri) =
            watch::channel((Some(window.clone()), vec![sibling, window.clone()]));
        let (_processes, processes) = watch::channel(vec![steam]);
        let monitor = Monitors { niri, processes };
        assert_eq!(monitor.current(), Some(window));
    }

    #[test]
    fn background_niri_windows_reach_resident_snapshot() {
        let (tx, niri) = watch::channel(Desktop::default());
        let (_processes, processes) = watch::channel(Vec::new());
        let mut monitor = Monitors { niri, processes };
        let app = |name: &str| App {
            source: Source::Niri,
            app_id: name.into(),
            title: name.into(),
            pid: None,
        };
        tx.send_replace((Some(app("menu")), vec![app("menu"), app("game")]));
        assert_eq!(monitor.current().unwrap().app_id, "menu");
        assert!(
            monitor
                .changes()
                .unwrap()
                .iter()
                .any(|a| a.app_id == "game")
        );
        tx.send_replace((Some(app("menu")), vec![app("menu")]));
        assert_eq!(monitor.changes().unwrap().len(), 1);
    }
    #[test]
    fn steam_proton_and_reaper_ids_are_exact() {
        assert_eq!(steam_id(b"", b"X=1\0SteamAppId=123\0"), Some(123));
        assert_eq!(
            steam_id(b"", b"SteamAppId=0\0STEAM_COMPAT_APP_ID=42\0"),
            Some(42)
        );
        assert_eq!(
            steam_id(b"reaper\0SteamLaunch\0AppId=990\0--\0", b""),
            Some(990)
        );
        assert_eq!(steam_id(b"reaper SteamLaunch AppId=451", b""), Some(451));
        assert_eq!(
            steam_id(b"editor AppId=5", b"OtherSteamAppId=45\0SteamAppId=22x\0"),
            None
        );
        assert_eq!(steam_id(b"SteamLaunch AppId=4294967296", b""), None);
    }
}
