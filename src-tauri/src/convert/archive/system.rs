// RAR, ISO, CAB, XAR, CPIO, LHA, DEB and .Z through the archiver the operating system
// already has: bsdtar (libarchive) ships with macOS (/usr/bin/bsdtar) and with Windows 10
// and 11 (System32\tar.exe; RAR needs Windows 11). Linux has it when `bsdtar` is
// installed. RAR's own code may not be used to write RAR files and has no open licence,
// so flipfile doesn't bundle it.
//
// bsdtar refuses names with `..` and absolute paths unless told otherwise, and the
// result lands in the same `Staging` folder as everything else (it then only checks
// what came out).

use std::path::{Path, PathBuf};
use std::process::Command;

fn bsdtar() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    let candidates = vec![PathBuf::from("/usr/bin/bsdtar")];
    #[cfg(windows)]
    let candidates = vec![PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into())).join("System32\\tar.exe")];
    #[cfg(all(unix, not(target_os = "macos")))]
    let candidates: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).map(|dir| dir.join("bsdtar")).collect())
        .unwrap_or_default();
    candidates.into_iter().find(|p| p.is_file())
}

/// Extracts `archive` into the (empty) folder `into`
pub(super) fn extract(archive: &Path, into: &Path, password: Option<&str>) -> Result<(), String> {
    let Some(tar) = bsdtar() else {
        return Err(if cfg!(target_os = "linux") {
            "can be opened once bsdtar (libarchive-tools) is installed".into()
        } else {
            "is in a format this computer can't open".into()
        });
    };
    let mut command = Command::new(tar);
    command.arg("-x").arg("-f").arg(archive).arg("-C").arg(into).arg("--no-same-owner");
    if let Some(password) = password {
        command.arg("--passphrase").arg(password);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.output().map_err(|e| format!("could not be opened: {e}"))?;
    if output.status.success() {
        return Ok(());
    }
    let message = String::from_utf8_lossy(&output.stderr).to_lowercase();
    Err(if message.contains("passphrase") || message.contains("encrypt") || message.contains("password") {
        if password.is_some() { super::WRONG_PASSWORD.into() } else { super::LOCKED.into() }
    } else if message.contains("unrecognized archive format") || message.contains("not supported") || message.contains("unsupported") {
        if cfg!(windows) && message.contains("rar") {
            "is a RAR archive, which Windows 11 can open (this Windows can't)".into()
        } else {
            "is in a format this computer can't open".into()
        }
    } else if message.contains("multi-volume") || message.contains("multivolume") {
        "is one part of a split archive; flipfile can't join parts yet".into()
    } else {
        let first = message.lines().find(|l| !l.trim().is_empty()).unwrap_or("unknown error").trim().to_string();
        format!("is damaged or incomplete ({first})")
    })
}
