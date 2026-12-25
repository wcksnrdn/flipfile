// Downloading one large file: streamed to `<name>.part`, picked up where it stopped when
// the connection drops or the app quits, and checked against its size and SHA-256 before
// it gets its own name. Nothing unchecked is ever used.

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use sha2::{Digest, Sha256};

/// What is downloaded, and how it is known to be the right file
pub struct Wanted<'a> {
    pub url: &'a str,
    pub size: u64,
    pub sha256: &'a str,
}

#[derive(Debug, PartialEq)]
pub enum Failure {
    Cancelled,
    Failed(String),
    /// The connection, not the file: worth trying again
    Dropped(String),
}

/// How often in a row a dropped connection is tried again without a single new byte
const TRIES: u32 = 5;

/// What `<name>.part` holds so far, and its hash
struct Progress {
    have: u64,
    hasher: Sha256,
}

/// reqwest is built without a crypto provider of its own (as the updater uses it)
fn use_ring() {
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
}

/// For the engine on this computer (server.rs): never through a proxy
pub fn local_client() -> Result<reqwest::Client, String> {
    use_ring();
    reqwest::Client::builder().no_proxy().build().map_err(|e| e.to_string())
}

fn client() -> Result<reqwest::Client, Failure> {
    use_ring();
    reqwest::Client::builder()
        .user_agent("flipfile")
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| Failure::Failed(e.to_string()))
}

/// Downloads `wanted` to `dest`. `on_bytes` hears every new byte count. Blocks; call it
/// from a thread of its own.
pub fn fetch(wanted: &Wanted, dest: &Path, cancel: &AtomicBool, on_bytes: &mut dyn FnMut(u64)) -> Result<(), Failure> {
    let part = part_of(dest);
    if let Some(dir) = dest.parent() {
        fs::create_dir_all(dir).map_err(save_error)?;
    }
    let mut progress = resume(&part, wanted.size, cancel)?;
    let client = client()?;
    let mut tries = 0;
    while progress.have < wanted.size {
        let before = progress.have;
        on_bytes(before);
        let got = tauri::async_runtime::block_on(transfer(&client, wanted, &part, &mut progress, cancel, on_bytes));
        match got {
            Ok(()) => {}
            Err(Failure::Dropped(message)) => {
                tries = if progress.have > before { 0 } else { tries + 1 };
                if tries >= TRIES {
                    return Err(Failure::Failed(message));
                }
                pause(tries, cancel)?;
            }
            Err(other) => return Err(other),
        }
    }
    if hex(&progress.hasher.finalize()) != wanted.sha256 {
        let _ = fs::remove_file(&part);
        return Err(Failure::Failed("the download did not match its checksum, so it was not used".into()));
    }
    fs::rename(&part, dest).map_err(save_error)
}

pub fn part_of(dest: &Path) -> std::path::PathBuf {
    let mut name = dest.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    dest.with_file_name(name)
}

/// One request for what is still missing
async fn transfer(
    client: &reqwest::Client,
    wanted: &Wanted<'_>,
    part: &Path,
    progress: &mut Progress,
    cancel: &AtomicBool,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<(), Failure> {
    let mut request = client.get(wanted.url);
    if progress.have > 0 {
        request = request.header(reqwest::header::RANGE, format!("bytes={}-", progress.have));
    }
    let mut response = request.send().await.map_err(|e| Failure::Dropped(format!("could not download ({})", cause(&e))))?;
    // Redirects stay on HTTPS (a local server only in tests and debug builds)
    let local = cfg!(any(test, debug_assertions)) && response.url().host_str() == Some("127.0.0.1");
    if response.url().scheme() != "https" && !local {
        return Err(Failure::Failed("the download was sent to an insecure address".into()));
    }
    let status = response.status();
    if !status.is_success() {
        let message = format!("could not download (HTTP {})", status.as_u16());
        let busy = status.is_server_error() || status == reqwest::StatusCode::TOO_MANY_REQUESTS;
        return Err(if busy { Failure::Dropped(message) } else { Failure::Failed(message) });
    }
    let resumed = status == reqwest::StatusCode::PARTIAL_CONTENT;
    if !resumed {
        // The whole file again: the server ignored the range
        *progress = Progress { have: 0, hasher: Sha256::new() };
    }
    let mut out = OpenOptions::new()
        .create(true)
        .write(true)
        .append(resumed)
        .truncate(!resumed)
        .open(part)
        .map_err(save_error)?;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(Failure::Cancelled);
        }
        let chunk = match response.chunk().await {
            Ok(Some(chunk)) => chunk,
            Ok(None) => break,
            Err(e) => return Err(Failure::Dropped(format!("the download stopped ({})", cause(&e)))),
        };
        if progress.have + chunk.len() as u64 > wanted.size {
            drop(out);
            let _ = fs::remove_file(part);
            return Err(Failure::Failed("the download is larger than it should be".into()));
        }
        out.write_all(&chunk).map_err(save_error)?;
        progress.hasher.update(&chunk);
        progress.have += chunk.len() as u64;
        on_bytes(progress.have);
    }
    out.sync_all().map_err(save_error)?;
    if progress.have < wanted.size {
        return Err(Failure::Dropped("the download stopped early".into()));
    }
    Ok(())
}

/// What an earlier download left in `part`, hashed (nothing if it is more than the file)
fn resume(part: &Path, size: u64, cancel: &AtomicBool) -> Result<Progress, Failure> {
    let mut progress = Progress { have: 0, hasher: Sha256::new() };
    let Ok(mut file) = File::open(part) else { return Ok(progress) };
    if file.metadata().map_or(0, |m| m.len()) > size {
        drop(file);
        let _ = fs::remove_file(part);
        return Ok(progress);
    }
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(Failure::Cancelled);
        }
        let n = file.read(&mut buffer).map_err(save_error)?;
        if n == 0 {
            return Ok(progress);
        }
        progress.hasher.update(&buffer[..n]);
        progress.have += n as u64;
    }
}

/// Waits before trying again, longer each time; a stop doesn't have to wait for it
fn pause(tries: u32, cancel: &AtomicBool) -> Result<(), Failure> {
    let steps = if cfg!(test) { 1 } else { 10u32 << tries.min(5) };
    for _ in 0..steps {
        if cancel.load(Ordering::Relaxed) {
            return Err(Failure::Cancelled);
        }
        std::thread::sleep(Duration::from_millis(if cfg!(test) { 5 } else { 100 }));
    }
    Ok(())
}

/// What went wrong underneath: reqwest's own message only names the URL
fn cause(e: &reqwest::Error) -> String {
    let mut deepest: &dyn std::error::Error = e;
    while let Some(source) = deepest.source() {
        deepest = source;
    }
    deepest.to_string()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn save_error(e: std::io::Error) -> Failure {
    Failure::Failed(match e.kind() {
        ErrorKind::StorageFull => "there is not enough free disk space".into(),
        _ => format!("could not save the download ({e})"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    /// Serves `data`, one connection per entry of `limits`: at most that many bytes, then
    /// it hangs up. Returns its address and the Range headers it was sent.
    fn serve(data: Vec<u8>, limits: Vec<usize>, ranges: bool) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/model", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(vec![]));
        let log = seen.clone();
        std::thread::spawn(move || {
            for limit in limits {
                let (mut stream, _) = listener.accept().unwrap();
                let mut range = String::new();
                for line in BufReader::new(stream.try_clone().unwrap()).lines() {
                    let line = line.unwrap().to_lowercase();
                    if line.is_empty() {
                        break;
                    }
                    if let Some(value) = line.strip_prefix("range: ") {
                        range = value.to_string();
                    }
                }
                log.lock().unwrap().push(range.clone());
                let from: usize = range.strip_prefix("bytes=").and_then(|r| r.trim_end_matches('-').parse().ok()).unwrap_or(0);
                let from = if ranges { from } else { 0 };
                let status = if from > 0 { "206 Partial Content" } else { "200 OK" };
                let body = &data[from..];
                let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                let _ = stream.write_all(&body[..limit.min(body.len())]);
            }
        });
        (url, seen)
    }

    fn sample() -> (Vec<u8>, String) {
        let data: Vec<u8> = (0..300_000u32).map(|i| (i * 7 % 251) as u8).collect();
        let hash = hex(&Sha256::digest(&data));
        (data, hash)
    }

    fn folder(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("flipfile-download-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_dropped_download_goes_on_where_it_stopped() {
        let (data, hash) = sample();
        let (url, seen) = serve(data.clone(), vec![100_000, usize::MAX], true);
        let dest = folder("resume").join("model");
        let mut last = 0;
        let wanted = Wanted { url: &url, size: data.len() as u64, sha256: &hash };
        fetch(&wanted, &dest, &AtomicBool::new(false), &mut |n| last = n).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), data);
        assert_eq!(last, data.len() as u64);
        assert!(!part_of(&dest).exists());
        let seen = seen.lock().unwrap();
        assert_eq!(seen[0], "");
        assert!(seen[1].starts_with("bytes=") && seen[1] != "bytes=0-", "{seen:?}");
    }

    #[test]
    fn a_part_from_an_earlier_run_is_kept_or_replaced() {
        let (data, hash) = sample();
        let dest = folder("earlier").join("model");
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        for ranges in [true, false] {
            let _ = fs::remove_file(&dest);
            fs::write(part_of(&dest), &data[..50_000]).unwrap();
            let (url, seen) = serve(data.clone(), vec![usize::MAX], ranges);
            let wanted = Wanted { url: &url, size: data.len() as u64, sha256: &hash };
            fetch(&wanted, &dest, &AtomicBool::new(false), &mut |_| {}).unwrap();
            assert_eq!(fs::read(&dest).unwrap(), data);
            assert_eq!(*seen.lock().unwrap(), ["bytes=50000-"]);
        }
    }

    #[test]
    fn a_wrong_file_is_never_used() {
        let (mut data, hash) = sample();
        data[1234] ^= 1;
        let (url, _) = serve(data.clone(), vec![usize::MAX], true);
        let dest = folder("wrong").join("model");
        let wanted = Wanted { url: &url, size: data.len() as u64, sha256: &hash };
        let error = fetch(&wanted, &dest, &AtomicBool::new(false), &mut |_| {}).unwrap_err();
        assert!(matches!(error, Failure::Failed(m) if m.contains("checksum")));
        assert!(!dest.exists() && !part_of(&dest).exists());
    }

    #[test]
    fn a_stopped_download_keeps_what_it_has() {
        let (data, hash) = sample();
        let (url, _) = serve(data.clone(), vec![usize::MAX], true);
        let dest = folder("stop").join("model");
        let cancel = AtomicBool::new(false);
        let wanted = Wanted { url: &url, size: data.len() as u64, sha256: &hash };
        let stopped = fetch(&wanted, &dest, &cancel, &mut |n| {
            if n > 0 {
                cancel.store(true, Ordering::Relaxed);
            }
        });
        assert_eq!(stopped, Err(Failure::Cancelled));
        assert!(!dest.exists());
        assert!(fs::metadata(part_of(&dest)).unwrap().len() > 0);
    }

    #[test]
    fn a_missing_file_says_so_at_once() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/gone", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = BufReader::new(stream.try_clone().unwrap()).lines().take_while(|l| l.as_ref().is_ok_and(|l| !l.is_empty())).count();
            let _ = write!(stream, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        });
        let dest = folder("gone").join("model");
        let error = fetch(&Wanted { url: &url, size: 10, sha256: "" }, &dest, &AtomicBool::new(false), &mut |_| {}).unwrap_err();
        assert_eq!(error, Failure::Failed("could not download (HTTP 404)".into()));
    }
}
