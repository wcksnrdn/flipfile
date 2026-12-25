// External tools a conversion runs (ffmpeg, avconvert, afconvert) that can be stopped:
// pressing Esc on a busy circle (`cancel_conversion`) stops the running batches, and
// quitting flipfile kills every tool, instead of leaving a long video encode running
// after the app is gone.
//
// A batch is the thread `convert_batch` runs on plus its workers (`par_map` carries it
// over); tools run outside one, such as compress estimates, are only stopped on quit.

use std::cell::Cell;
use std::io::{BufReader, Read};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Batches are numbered from 1; every batch up to this one is cancelled
static CANCELLED_UPTO: AtomicU64 = AtomicU64::new(0);
static LATEST: AtomicU64 = AtomicU64::new(0);
static RUNNING: Mutex<Vec<Arc<Running>>> = Mutex::new(Vec::new());

thread_local! {
    static BATCH: Cell<Option<u64>> = const { Cell::new(None) };
}

struct Running {
    child: Mutex<Child>,
    batch: Option<u64>,
    killed: AtomicBool, // by a cancel, rather than failing on its own
}

impl Running {
    fn kill(&self) {
        self.killed.store(true, Ordering::SeqCst);
        let _ = self.child.lock().unwrap().kill();
    }
}

/// What a stopped file reports; the UI recognises it (src/app/lib/batchReport.ts)
const CANCELLED_ERROR: &str = "cancelled";

/// The batch this thread works for, while it lasts
pub(crate) struct InBatch(Option<u64>);

impl Drop for InBatch {
    fn drop(&mut self) {
        BATCH.with(|b| b.set(self.0));
    }
}

/// Starts a new batch on this thread
pub(crate) fn begin() -> InBatch {
    enter(Some(LATEST.fetch_add(1, Ordering::SeqCst) + 1))
}

/// Joins `batch` (from `current` on the thread that started it)
pub(crate) fn enter(batch: Option<u64>) -> InBatch {
    InBatch(BATCH.with(|b| b.replace(batch)))
}

pub(crate) fn current() -> Option<u64> {
    BATCH.with(Cell::get)
}

/// True once this thread's batch was cancelled: files it hasn't started are skipped
pub(crate) fn cancelled() -> bool {
    current().is_some_and(|b| b <= CANCELLED_UPTO.load(Ordering::SeqCst))
}

pub(super) fn cancelled_err(name: &str) -> String {
    format!("\"{name}\": {CANCELLED_ERROR}")
}

/// Stops every batch running now; the next one starts fresh.
#[tauri::command]
pub fn cancel_conversion() {
    let upto = LATEST.load(Ordering::SeqCst);
    CANCELLED_UPTO.fetch_max(upto, Ordering::SeqCst);
    for running in RUNNING.lock().unwrap().iter() {
        if running.batch.is_some_and(|b| b <= upto) {
            running.kill();
        }
    }
}

/// Kills every tool still running, as flipfile quits
pub fn kill_all() {
    CANCELLED_UPTO.fetch_max(LATEST.load(Ordering::SeqCst), Ordering::SeqCst);
    for running in RUNNING.lock().unwrap().iter() {
        running.kill();
    }
}

/// Runs `cmd` to the end. `on_line` hears each line it prints on stdout (lines may end in
/// `\r`, as progress meters do); stderr's last line is the error when it fails.
pub(super) fn run(mut cmd: Command, name: &str, on_line: Option<&(dyn Fn(&str) + Sync)>) -> Result<(), String> {
    if cancelled() {
        return Err(cancelled_err(name));
    }
    cmd.stdin(Stdio::null())
        .stdout(if on_line.is_some() { Stdio::piped() } else { Stdio::null() })
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("\"{name}\": {e}"))?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let running = Arc::new(Running { child: Mutex::new(child), batch: current(), killed: AtomicBool::new(false) });
    RUNNING.lock().unwrap().push(running.clone());
    // A cancel that came between the check above and the registration
    if cancelled() {
        running.kill();
    }

    let (status, last_err) = std::thread::scope(|s| {
        // Both pipes are drained while the tool runs, or a full pipe would stall it
        let err_reader = s.spawn(move || {
            let mut text = String::new();
            if let Some(err) = stderr {
                let _ = BufReader::new(err).read_to_string(&mut text);
            }
            text.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or("conversion failed").to_string()
        });
        if let (Some(out), Some(on_line)) = (stdout, on_line) {
            s.spawn(move || read_lines(out, on_line));
        }
        // Polled rather than waited on, so a cancel can take the lock and kill it
        let mut pause = Duration::from_millis(2);
        let status = loop {
            match running.child.lock().unwrap().try_wait() {
                Ok(Some(status)) => break Ok(status),
                Ok(None) => {}
                Err(e) => break Err(e),
            }
            std::thread::sleep(pause);
            pause = (pause * 2).min(Duration::from_millis(50));
        };
        (status, err_reader.join().unwrap_or_default())
    });
    RUNNING.lock().unwrap().retain(|r| !Arc::ptr_eq(r, &running));

    let status = status.map_err(|e| format!("\"{name}\": {e}"))?;
    if running.killed.load(Ordering::SeqCst) {
        Err(cancelled_err(name))
    } else if status.success() {
        Ok(())
    } else {
        Err(format!("\"{name}\": {last_err}"))
    }
}

/// A tool that keeps running beside the batch that started it (the translation engine): it
/// stops with the batch, with flipfile, or when this is dropped.
pub(crate) struct Companion(Arc<Running>);

impl Companion {
    /// `take` gets the started tool's pipes
    pub(crate) fn start(mut cmd: Command, take: impl FnOnce(&mut Child)) -> std::io::Result<Self> {
        let mut child = cmd.stdin(Stdio::null()).spawn()?;
        take(&mut child);
        let running = Arc::new(Running { child: Mutex::new(child), batch: current(), killed: AtomicBool::new(false) });
        RUNNING.lock().unwrap().push(running.clone());
        // A cancel that came just before the registration
        if cancelled() {
            running.kill();
        }
        Ok(Companion(running))
    }

    pub(crate) fn alive(&self) -> bool {
        matches!(self.0.child.lock().unwrap().try_wait(), Ok(None))
    }
}

impl Drop for Companion {
    fn drop(&mut self) {
        self.0.kill();
        let _ = self.0.child.lock().unwrap().wait();
        RUNNING.lock().unwrap().retain(|r| !Arc::ptr_eq(r, &self.0));
    }
}

fn read_lines(out: impl Read, on_line: &(dyn Fn(&str) + Sync)) {
    let mut line = Vec::new();
    for byte in BufReader::new(out).bytes() {
        let Ok(byte) = byte else { break };
        if matches!(byte, b'\n' | b'\r') {
            if !line.is_empty() {
                on_line(&String::from_utf8_lossy(&line));
                line.clear();
            }
        } else {
            line.push(byte);
        }
    }
    if !line.is_empty() {
        on_line(&String::from_utf8_lossy(&line));
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn lines_split_on_carriage_returns_too() {
        let seen = Mutex::new(Vec::new());
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", "printf 'a: 1%%\\ra: 50%%\\rdone\\nlast'"]);
        run(cmd, "x", Some(&|l: &str| seen.lock().unwrap().push(l.to_string()))).unwrap();
        assert_eq!(*seen.lock().unwrap(), ["a: 1%", "a: 50%", "done", "last"]);
    }

    #[test]
    fn failures_report_stderrs_last_line() {
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", "echo first >&2; echo 'bad input' >&2; exit 3"]);
        assert_eq!(run(cmd, "clip.mov", None), Err("\"clip.mov\": bad input".into()));
    }

    #[test]
    fn a_companion_stops_with_its_batch_and_when_dropped() {
        let sleep = || {
            let mut cmd = Command::new("/bin/sleep");
            cmd.arg("30");
            Companion::start(cmd, |_| {}).unwrap()
        };
        let _batch = begin();
        let (kept, dropped) = (sleep(), sleep());
        assert!(kept.alive() && dropped.alive());
        let started = std::time::Instant::now();
        drop(dropped);
        cancel_conversion();
        while kept.alive() {
            assert!(started.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn cancel_stops_the_batch_and_nothing_else() {
        let started = std::time::Instant::now();
        let _batch = begin();
        let batch = current();
        std::thread::scope(|s| {
            let sleep = |secs: &str| {
                let mut cmd = Command::new("/bin/sleep");
                cmd.arg(secs);
                cmd
            };
            let job = s.spawn(move || {
                let _in = enter(batch);
                run(sleep("30"), "long.mov", None)
            });
            // A tool outside any batch (a compress estimate) keeps running
            let outside = s.spawn(move || run(sleep("1"), "estimate.mov", None));
            std::thread::sleep(Duration::from_millis(200));
            cancel_conversion();
            assert_eq!(job.join().unwrap(), Err(cancelled_err("long.mov")));
            assert_eq!(outside.join().unwrap(), Ok(()));
        });
        assert!(started.elapsed() < Duration::from_secs(5));
        // The cancelled batch starts nothing more; the next one runs
        assert_eq!(run(Command::new("/usr/bin/true"), "next.mov", None), Err(cancelled_err("next.mov")));
        let _next = begin();
        assert_eq!(run(Command::new("/usr/bin/true"), "next.mov", None), Ok(()));
    }
}
