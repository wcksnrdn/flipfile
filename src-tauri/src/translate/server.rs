// The engine that runs the translation models: llama.cpp's own server, bundled with the
// app (scripts/fetch-llama.mjs), started when a translation begins and stopped with it.
//
// It is a program of its own rather than a library in flipfile: whisper.cpp already brings
// its own copy of the same tensor library (ggml), and gigabytes of model are given back the
// moment it ends. It listens on this computer only (127.0.0.1), on a port and with a key
// made for this one run, and is told never to use the network.

use std::io::Read;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::convert::process::{cancelled, Companion};

/// How many texts are translated at once
pub const PARALLEL: usize = 8;
/// Tokens for all of them together, in one shared pool (--kv-unified): 3072 each on average,
/// far more than a paragraph and its context. Shared, the instructions every text starts
/// with are also read only once.
const CONTEXT: usize = 3072 * PARALLEL;
/// A large model on a slow disk
const START_LIMIT: Duration = Duration::from_secs(180);
/// One text; the longest take well under a minute
const ANSWER_LIMIT: Duration = Duration::from_secs(300);

static ENGINE: OnceLock<PathBuf> = OnceLock::new();

pub fn set_engine_dir(dir: PathBuf) {
    let _ = ENGINE.set(dir);
}

fn program() -> PathBuf {
    let dir = ENGINE.get().cloned().unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("llama"));
    dir.join(if cfg!(windows) { "llama-server.exe" } else { "llama-server" })
}

/// Whether this computer can run it: there is no engine for Intel Macs, and the one for
/// Apple silicon needs macOS 13.3
pub fn available() -> bool {
    static AVAILABLE: OnceLock<bool> = OnceLock::new();
    *AVAILABLE.get_or_init(|| {
        if cfg!(target_os = "macos") {
            // Asked, because an older macOS refuses to load it
            quiet(&mut Command::new(program())).arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
        } else {
            program().is_file()
        }
    })
}

/// No console window flashes up on Windows
fn quiet(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

pub struct Server {
    process: Companion,
    client: reqwest::Client,
    base: String,
    key: String,
}

impl Server {
    /// Starts the engine with `model` and waits until it answers
    pub fn start(model: &Path) -> Result<Server, String> {
        let port = free_port()?;
        let key = random_key()?;
        let mut cmd = Command::new(program());
        quiet(&mut cmd)
            .arg("--model")
            .arg(model)
            .args(["--host", "127.0.0.1", "--port", &port.to_string()])
            .args(["--n-gpu-layers", "99", "--ctx-size", &CONTEXT.to_string(), "--parallel", &PARALLEL.to_string(), "--kv-unified"])
            .args(["--jinja", "--no-ui", "--no-slots", "--offline", "--cache-ram", "0"])
            // Should flipfile ever be killed, an engine left behind lets go of the model
            .args(["--sleep-idle-seconds", "120"])
            // (not an argument: those are visible to every user of the computer)
            .env("LLAMA_API_KEY", &key)
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        let (process, log) = {
            let mut log = None;
            let process = Companion::start(cmd, |child| log = child.stderr.take()).map_err(|e| format!("the translation engine could not start ({e})"))?;
            (process, last_lines(log))
        };
        let server = Server { process, client: super::download::local_client()?, base: format!("http://127.0.0.1:{port}"), key };
        let started = Instant::now();
        loop {
            if cancelled() {
                return Err("cancelled".into());
            }
            if !server.process.alive() {
                std::thread::sleep(Duration::from_millis(50)); // its last words
                let log = log.lock().unwrap();
                let memory = ["out of memory", "failed to allocate", "OutOfMemory", "ErrorOutOfDeviceMemory"].iter().any(|m| log.contains(m));
                return Err(if memory {
                    "this computer doesn't have enough free memory for the model".into()
                } else {
                    format!("the translation engine stopped ({})", log.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("no reason given").trim())
                });
            }
            if server.healthy() {
                return Ok(server);
            }
            if started.elapsed() > START_LIMIT {
                return Err("the translation engine took too long to start".into());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn healthy(&self) -> bool {
        tauri::async_runtime::block_on(async {
            let request = self.client.get(format!("{}/health", self.base)).timeout(Duration::from_secs(2));
            request.send().await.is_ok_and(|r| r.status().is_success())
        })
    }

    /// The model's answer to `prompt`, of at most `most` tokens. `temperature` 0 always
    /// gives the same answer.
    pub fn ask(&self, prompt: &str, most: usize, temperature: f32) -> Result<String, String> {
        let body = json!({
            "messages": [{ "role": "user", "content": prompt }],
            "temperature": temperature, "top_p": 0.6, "top_k": 20, "repeat_penalty": 1.05,
            "max_tokens": most,
        });
        let answer: Result<Vec<u8>, String> = tauri::async_runtime::block_on(async {
            let response = self
                .client
                .post(format!("{}/v1/chat/completions", self.base))
                .timeout(ANSWER_LIMIT)
                .bearer_auth(&self.key)
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body.to_string())
                .send()
                .await
                .map_err(|e| e.to_string())?;
            if !response.status().is_success() {
                return Err(format!("HTTP {}", response.status().as_u16()));
            }
            Ok(response.bytes().await.map_err(|e| e.to_string())?.to_vec())
        });
        if cancelled() {
            return Err("cancelled".into());
        }
        let answer = answer.map_err(|e| if self.process.alive() { format!("the translation engine did not answer ({e})") } else { "the translation engine stopped".into() })?;
        let answer: Value = serde_json::from_slice(&answer).map_err(|e| e.to_string())?;
        answer["choices"][0]["message"]["content"].as_str().map(|t| t.trim().to_string()).ok_or_else(|| "the translation engine gave no answer".into())
    }
}

fn free_port() -> Result<u16, String> {
    TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map(|a| a.port()).map_err(|e| format!("the translation engine could not start ({e})"))
}

fn random_key() -> Result<String, String> {
    let mut bytes = [0u8; 24];
    rustls::crypto::ring::default_provider().secure_random.fill(&mut bytes).map_err(|_| "no random numbers".to_string())?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// Keeps reading what the engine reports (a full pipe would stall it), and the end of it
fn last_lines(log: Option<std::process::ChildStderr>) -> Arc<Mutex<String>> {
    const KEPT: usize = 8000;
    let kept = Arc::new(Mutex::new(String::new()));
    if let Some(mut log) = log {
        let kept = kept.clone();
        std::thread::spawn(move || {
            let mut buffer = [0u8; 4096];
            while let Ok(n @ 1..) = log.read(&mut buffer) {
                let mut kept = kept.lock().unwrap();
                kept.push_str(&String::from_utf8_lossy(&buffer[..n]));
                if kept.len() > 2 * KEPT {
                    let cut = (kept.len() - KEPT..).find(|&i| kept.is_char_boundary(i)).unwrap_or(0);
                    kept.drain(..cut);
                }
            }
        });
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_long_and_never_the_same() {
        let (a, b) = (random_key().unwrap(), random_key().unwrap());
        assert!(a.len() == 48 && a != b);
    }

    #[test]
    fn a_file_that_is_no_model_says_so() {
        if !available() {
            return;
        }
        let path = std::env::temp_dir().join(format!("flipfile-no-model-{}.gguf", std::process::id()));
        std::fs::write(&path, b"not a model").unwrap();
        let error = Server::start(&path).err().unwrap();
        assert!(error.contains("stopped"), "{error}");
        let _ = std::fs::remove_file(&path);
    }

    /// FLIPFILE_TRANSLATE_MODEL=<a .gguf> cargo test --lib server -- --ignored
    #[test]
    #[ignore = "needs a downloaded model"]
    fn a_model_answers_and_strangers_are_refused() {
        let model = std::env::var("FLIPFILE_TRANSLATE_MODEL").expect("FLIPFILE_TRANSLATE_MODEL");
        let server = Server::start(Path::new(&model)).unwrap();
        let prompt = "Translate the following text into Indonesian. Note that you should only output the translated result without any additional explanation:\n\nThe library opens at nine.";
        let answer = server.ask(prompt, 60, 0.0).unwrap();
        assert!(answer.to_lowercase().contains("perpustakaan"), "{answer}");
        assert_eq!(server.ask(prompt, 60, 0.0).unwrap(), answer);
        let stranger = Server { process: server.process, client: server.client, base: server.base, key: "wrong".into() };
        assert!(stranger.ask(prompt, 60, 0.0).unwrap_err().contains("401"));
    }
}
