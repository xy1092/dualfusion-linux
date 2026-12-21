use std::{io, process::Command};

/// Call once on the input thread, never on a Tokio executor thread.
pub fn promote() {
    let thread = std::thread::current();
    let name = thread.name().unwrap_or("realtime");
    let priority = 10;
    let param = libc::sched_param {
        sched_priority: priority,
    };
    // SAFETY: pid zero denotes this thread and param lives through the syscall.
    if unsafe { libc::sched_setscheduler(0, libc::SCHED_FIFO, &param) } == 0 {
        eprintln!("{name}: SCHED_FIFO {priority}");
        return;
    }
    let err = io::Error::last_os_error();
    // SAFETY: gettid takes no arguments.
    let tid = unsafe { libc::gettid() };
    let rtkit = Command::new("busctl")
        .args([
            "--system",
            "--timeout=1s",
            "call",
            "org.freedesktop.RealtimeKit1",
            "/org/freedesktop/RealtimeKit1",
            "org.freedesktop.RealtimeKit1",
            "MakeThreadRealtimeWithPID",
            "ttu",
            &std::process::id().to_string(),
            &tid.to_string(),
            &priority.to_string(),
        ])
        .output();
    if rtkit.is_ok_and(|r| r.status.success()) {
        eprintln!("{name}: RTKit enabled");
    } else {
        eprintln!("{name}: FIFO unavailable ({err}), RTKit unavailable; using normal priority");
    }
}
