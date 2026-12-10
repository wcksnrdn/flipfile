// Where an archive's contents are written while it is extracted: a folder of its own
// that only becomes visible once everything is out (see `Staging::finish` in mod.rs).
//
// Archives come from anywhere, so nothing in one is trusted:
// - names: absolute paths, `..`, drive letters and (on Windows) reserved names are
//   rewritten or refused, so nothing is ever written outside the folder ("zip slip");
// - links: symbolic links are created only after every file is written (no file can be
//   written through one) and only when they point inside the folder; hard links copy a
//   file that was already extracted;
// - size: what is written is counted against the free disk space, so a "zip bomb"
//   stops with an error instead of filling the disk.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::SystemTime;

const MB: u64 = 1 << 20;
/// More entries than any real archive has: a header that claims billions is an attack
const MAX_ENTRIES: usize = 2_000_000;

/// Progress through an archive, by bytes, reported as steps out of 1000
pub(crate) struct Meter<'a> {
    total: u64,
    done: AtomicU64,
    last: AtomicUsize,
    /// The share of the whole job this meter covers: repacking extracts, then packs
    span: (usize, usize),
    report: &'a (dyn Fn(usize, usize) + Sync),
}

impl<'a> Meter<'a> {
    pub(crate) fn new(total: u64, report: &'a (dyn Fn(usize, usize) + Sync)) -> Self {
        Meter::part(total, (0, 1000), report)
    }

    /// A meter that moves from `span.0` to `span.1` (of 1000)
    pub(crate) fn part(total: u64, span: (usize, usize), report: &'a (dyn Fn(usize, usize) + Sync)) -> Self {
        Meter { total: total.max(1), done: AtomicU64::new(0), last: AtomicUsize::new(usize::MAX), span, report }
    }

    /// Jumps to the end, for work whose progress can't be followed
    pub(crate) fn complete(&self) {
        self.add(self.total);
    }

    pub(crate) fn add(&self, bytes: u64) {
        let done = self.done.fetch_add(bytes, Ordering::Relaxed).saturating_add(bytes);
        let fraction = done.min(self.total) as f64 / self.total as f64;
        let step = self.span.0 + ((self.span.1 - self.span.0) as f64 * fraction) as usize;
        if self.last.swap(step, Ordering::Relaxed) != step {
            (self.report)(step, 1000);
        }
    }
}

/// Counts what is read through it on a meter
pub(crate) struct Counted<'m, 'a, R> {
    pub(crate) inner: R,
    pub(crate) meter: &'m Meter<'a>,
}

impl<R: Read> Read for Counted<'_, '_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.meter.add(n as u64);
        Ok(n)
    }
}

impl<R: io::Seek> io::Seek for Counted<'_, '_, R> {
    fn seek(&mut self, pos: io::SeekFrom) -> io::Result<u64> {
        self.inner.seek(pos)
    }
}

/// A safe relative path for an entry name, or `None` when the name must be skipped
/// (empty, or climbing out with `..`). Both `/` and `\` separate folders, since archives
/// made on Windows use either.
pub(crate) fn safe_path(name: &str) -> Option<PathBuf> {
    let mut path = PathBuf::new();
    for part in name.split(['/', '\\']) {
        match part {
            "" | "." => continue,
            ".." => return None,
            _ => {}
        }
        // "C:" at the start of a Windows path
        if path.as_os_str().is_empty() && part.len() == 2 && part.ends_with(':') {
            continue;
        }
        let part = clean_component(part);
        if part.is_empty() {
            continue;
        }
        path.push(part);
    }
    // Belt and braces: whatever the rules above missed, only plain names remain
    if path.as_os_str().is_empty() || !path.components().all(|c| matches!(c, Component::Normal(_))) {
        return None;
    }
    Some(path)
}

/// One folder or file name, made valid on this system
fn clean_component(part: &str) -> String {
    let mut s: String = part.chars().map(|c| if c == '\0' || (cfg!(windows) && (c < ' ' || "<>:\"|?*".contains(c))) { '_' } else { c }).collect();
    if cfg!(windows) {
        // Windows drops trailing dots and spaces, and reserves device names
        while s.ends_with('.') || s.ends_with(' ') {
            s.pop();
        }
        let base = s.split('.').next().unwrap_or("").to_ascii_uppercase();
        let reserved = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || ((base.starts_with("COM") || base.starts_with("LPT")) && base.len() == 4 && base.as_bytes()[3].is_ascii_digit());
        if reserved {
            s.insert(0, '_');
        }
    }
    s
}

/// Files that only matter to the computer that made the archive
pub(crate) fn is_junk(path: &Path) -> bool {
    path.components().any(|c| c.as_os_str() == "__MACOSX")
        || path.file_name().is_some_and(|n| n == ".DS_Store" || n == "Thumbs.db" || n == "desktop.ini")
}

/// Bytes free on the disk holding `dir`
pub(crate) fn free_space(dir: &Path) -> Option<u64> {
    #[cfg(unix)]
    {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        let c = CString::new(dir.as_os_str().as_bytes()).ok()?;
        let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
        // SAFETY: `c` is a valid C string and `stat` a writable statvfs
        if unsafe { libc::statvfs(c.as_ptr(), &mut stat) } != 0 {
            return None;
        }
        #[allow(clippy::unnecessary_cast)]
        Some(stat.f_bavail as u64 * stat.f_frsize as u64)
    }
    #[cfg(windows)]
    {
        use windows::core::HSTRING;
        use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
        let mut free = 0u64;
        // SAFETY: the out-pointer is a valid u64; the others may be null
        unsafe { GetDiskFreeSpaceExW(&HSTRING::from(dir.as_os_str()), Some(&mut free as *mut u64), None, None) }.ok()?;
        Some(free)
    }
}

/// The folder an archive is extracted into, and what has been written to it
pub(crate) struct Staging {
    pub(crate) root: PathBuf,
    /// Bytes that may still be written before the disk would be full
    room: u64,
    written: u64,
    pub(crate) files: usize,
    entries: usize,
    /// Symbolic links (where, pointing to), created last
    links: Vec<(PathBuf, String)>,
    /// Folders' modification times, set last (writing into a folder changes it)
    dir_times: Vec<(PathBuf, SystemTime)>,
    pub(crate) skipped: usize,
}

impl Staging {
    /// A new, empty folder at `root` (which must not exist yet)
    pub(crate) fn create(root: PathBuf) -> Result<Self, String> {
        fs::create_dir(&root).map_err(|e| format!("Could not create a folder for the files: {e}"))?;
        // Leave some room for the system: a full disk breaks more than flipfile
        let room = free_space(&root).map_or(u64::MAX, |free| free.saturating_sub(free / 50 + 64 * MB));
        Ok(Staging { root, room, written: 0, files: 0, entries: 0, links: vec![], dir_times: vec![], skipped: 0 })
    }

    #[cfg(test)]
    pub(crate) fn set_room(&mut self, room: u64) {
        self.room = room;
    }

    /// Refuses an archive whose listed contents are larger than the free space
    pub(crate) fn check_size(&self, total: u64) -> Result<(), String> {
        if total > self.room {
            return Err(format!("needs {} free, only {} left on the disk", gb(total), gb(self.room)));
        }
        Ok(())
    }

    fn count(&mut self) -> Result<(), String> {
        self.entries += 1;
        if self.entries > MAX_ENTRIES {
            return Err("has too many files".into());
        }
        Ok(())
    }

    /// Where `name` goes, creating the folders above it; `None` to skip it
    fn place(&mut self, name: &str) -> Result<Option<PathBuf>, String> {
        self.count()?;
        let Some(rel) = safe_path(name) else {
            self.skipped += 1;
            return Ok(None);
        };
        if is_junk(&rel) {
            return Ok(None);
        }
        let path = self.root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(write_err)?;
        }
        Ok(Some(path))
    }

    pub(crate) fn dir(&mut self, name: &str, modified: Option<SystemTime>) -> Result<(), String> {
        self.count()?;
        let Some(rel) = safe_path(name) else {
            return Ok(());
        };
        if is_junk(&rel) {
            return Ok(());
        }
        let path = self.root.join(rel);
        // A file of the same name came first: keep the file
        if path.symlink_metadata().is_ok_and(|m| !m.is_dir()) {
            return Ok(());
        }
        fs::create_dir_all(&path).map_err(write_err)?;
        if let Some(time) = modified {
            self.dir_times.push((path, time));
        }
        Ok(())
    }

    pub(crate) fn file(&mut self, name: &str, data: &mut dyn Read, mode: Option<u32>, modified: Option<SystemTime>) -> Result<(), String> {
        let Some(path) = self.place(name)? else {
            // Read past it anyway: a TAR's next entry follows this one's data
            io::copy(data, &mut io::sink()).map_err(read_err)?;
            return Ok(());
        };
        // The same name twice: the later entry wins, as in other extractors. Only
        // files can be in the way (links are created last).
        if let Ok(meta) = path.symlink_metadata() {
            if meta.is_dir() {
                self.skipped += 1;
                io::copy(data, &mut io::sink()).map_err(read_err)?;
                return Ok(());
            }
            fs::remove_file(&path).map_err(write_err)?;
        }
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            // Its permissions (executables stay executable), always readable and
            // writable by the user, never setuid/setgid/sticky
            options.mode(mode.map_or(0o644, |m| (m & 0o777) | 0o600));
        }
        #[cfg(not(unix))]
        let _ = mode;
        let file = options.open(&path).map_err(write_err)?;
        let mut out = Limited { inner: BufWriter::with_capacity(256 * 1024, file), room: self.room.saturating_sub(self.written), written: 0 };
        let copied = io::copy(data, &mut out);
        self.written += out.written;
        match copied {
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::StorageFull => {
                return Err(format!("is larger than the free space on the disk ({} left)", gb(self.room)));
            }
            Err(e) => return Err(read_err(e)),
        }
        let file = out.inner.into_inner().map_err(|e| write_err(e.into_error()))?;
        if let Some(time) = modified {
            let _ = file.set_modified(time);
        }
        self.files += 1;
        Ok(())
    }

    pub(crate) fn symlink(&mut self, name: &str, target: &str) -> Result<(), String> {
        if let Some(path) = self.place(name)? {
            self.links.push((path, target.to_string()));
        }
        Ok(())
    }

    /// A TAR hard link: a copy of a file extracted before it
    pub(crate) fn hard_link(&mut self, name: &str, target: &str) -> Result<(), String> {
        let Some(source) = safe_path(target).map(|rel| self.root.join(rel)) else {
            self.skipped += 1;
            return Ok(());
        };
        if !source.symlink_metadata().is_ok_and(|m| m.is_file()) {
            self.skipped += 1;
            return Ok(());
        }
        let Some(path) = self.place(name)? else {
            return Ok(());
        };
        if path == source {
            return Ok(());
        }
        if path.symlink_metadata().is_ok() {
            let _ = fs::remove_file(&path);
        }
        if fs::hard_link(&source, &path).is_err() {
            let size = source.metadata().map(|m| m.len()).unwrap_or(0);
            if self.written + size > self.room {
                return Err(format!("is larger than the free space on the disk ({} left)", gb(self.room)));
            }
            fs::copy(&source, &path).map_err(write_err)?;
            self.written += size;
        }
        self.files += 1;
        Ok(())
    }

    /// Creates the links that point inside the folder and sets the folders' times
    pub(crate) fn finish(&mut self) {
        for (path, target) in std::mem::take(&mut self.links) {
            if !self.link_stays_inside(&path, &target) || path.symlink_metadata().is_ok() {
                self.skipped += 1;
                continue;
            }
            #[cfg(unix)]
            if std::os::unix::fs::symlink(&target, &path).is_err() {
                self.skipped += 1;
            }
            // Creating links needs Developer Mode or admin rights on Windows
            #[cfg(not(unix))]
            {
                self.skipped += 1;
            }
        }
        // Deepest first, so setting a folder's time is not undone by its children
        self.dir_times.sort_by_key(|(p, _)| std::cmp::Reverse(p.components().count()));
        #[cfg(unix)]
        for (dir, time) in std::mem::take(&mut self.dir_times) {
            if let Ok(f) = File::open(&dir) {
                let _ = f.set_modified(time);
            }
        }
    }

    /// Whether a link at `path` to `target` resolves inside the folder, judged from
    /// the names alone (nothing on disk is followed)
    fn link_stays_inside(&self, path: &Path, target: &str) -> bool {
        if target.is_empty() || target.starts_with('/') || target.starts_with('\\') || target.contains(':') {
            return false;
        }
        let Ok(base) = path.parent().unwrap_or(&self.root).strip_prefix(&self.root) else {
            return false;
        };
        let mut depth = base.components().count() as isize;
        for part in target.split('/') {
            match part {
                "" | "." => {}
                ".." => depth -= 1,
                _ => depth += 1,
            }
            if depth < 0 {
                return false;
            }
        }
        true
    }
}

/// Stops writing at `room` bytes, with the error a full disk gives
struct Limited<W> {
    inner: W,
    room: u64,
    written: u64,
}

impl<W: Write> Write for Limited<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.written + buf.len() as u64 > self.room {
            return Err(io::Error::new(io::ErrorKind::StorageFull, "disk full"));
        }
        let n = self.inner.write(buf)?;
        self.written += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

fn gb(bytes: u64) -> String {
    if bytes >= 1 << 30 {
        format!("{:.1} GB", bytes as f64 / (1u64 << 30) as f64)
    } else {
        format!("{} MB", bytes.div_ceil(MB))
    }
}

pub(crate) fn write_err(e: io::Error) -> String {
    format!("could not be written: {e}")
}

pub(crate) fn read_err(e: io::Error) -> String {
    let text = e.to_string();
    if text.to_lowercase().contains("password") || text.to_lowercase().contains("encrypt") {
        return "is password-protected".into();
    }
    format!("is damaged or incomplete ({text})")
}
