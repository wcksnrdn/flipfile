// The Files room: packing files and folders into an archive, extracting archives, and
// converting one archive format into another.
//
// - ZIP, 7Z, TAR, TAR.GZ, TAR.XZ, TAR.ZST, TAR.BZ2: everything dropped goes into one
//   archive (write.rs). An archive dropped on another archive format is converted
//   instead (photos.rar -> photos.zip), with the same files inside.
// - Extract: every archive flipfile reads (read.rs, plus RAR, ISO, CAB and others
//   through the system's own archiver, system.rs) into a folder next to it, safely
//   (staging.rs). An archive holding a single file or folder gives that file or folder
//   itself, as macOS' Archive Utility does.
//
// - detect:  what kind of archive a file is, from its first bytes
// - clock:   local time for ZIP's MS-DOS dates

mod clock;
mod detect;
mod read;
mod staging;
mod system;
#[cfg(test)]
mod tests;
mod write;

pub(crate) use staging::free_space;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use tauri::ipc::Channel;

use super::input::file_name;
use super::output::named_output_path;
use super::{isolate, par_map, BatchResult, Converted, Progress};
use detect::{is_archive_file, sniff, Kind};
use staging::{Meter, Staging};
use write::{collect, Target};

pub(super) const EXTRACT: &str = "extract";

/// What an archive that needs a password says; the UI asks for one when it sees it
pub(super) const LOCKED: &str = "is password-protected";
pub(super) const WRONG_PASSWORD: &str = "wrong password: it didn't open the archive";

/// ZIP or 7Z with a password (AES-256)
fn is_locked(format: &str) -> bool {
    matches!(format, "zip-lock" | "7z-lock")
}

/// Whether `format` is one of the Files room's
pub(super) fn is_archive_target(format: &str) -> bool {
    format == EXTRACT || Target::from_format(format).is_some()
}

/// Shortest password a locked archive takes
const MIN_PASSWORD: usize = 4;

/// Runs a drop on an archive format or on Extract
pub(super) fn run(
    paths: &[String],
    format: &str,
    out_dir: Option<&Path>,
    progress: &Channel<Progress>,
    password: Option<&str>,
) -> Result<BatchResult, String> {
    let password = password.filter(|p| !p.is_empty());
    let single = paths.len() == 1;
    let report = |done: usize, total: usize| {
        if single {
            let _ = progress.send(Progress { done, total, unit: "step" });
        }
    };

    if format == EXTRACT {
        return Ok(each(paths, progress, |p| extract_file(Path::new(p), out_dir, &report, password)));
    }
    let target = Target::from_format(format).ok_or("This format is not supported yet")?;
    let lock = if is_locked(format) {
        match password {
            Some(p) if p.chars().count() >= MIN_PASSWORD => Some(p),
            Some(_) => return Err(format!("A password needs at least {MIN_PASSWORD} characters")),
            None => return Err("A password is needed to lock the archive".into()),
        }
    } else {
        None
    };

    // Archives dropped on another archive format are converted, each on its own
    let archives = paths.iter().all(|p| is_archive_file(Path::new(p)));
    // (an archive dropped on a locked format is locked, whatever its format)
    if archives && (lock.is_some() || paths.iter().all(|p| !is_already(Path::new(p), target))) {
        return Ok(each(paths, progress, |p| convert_archive(Path::new(p), target, out_dir, &report, password, lock)));
    }
    if single && archives {
        return Err(format!("\"{}\" is already a {}", file_name(Path::new(&paths[0])), target.ext().to_uppercase()));
    }
    pack(paths, target, out_dir, &report, lock)
}

/// One result per file, converted in parallel
fn each(paths: &[String], progress: &Channel<Progress>, f: impl Fn(&str) -> Result<Converted, String> + Sync) -> BatchResult {
    // Extracting is mostly disk work: two at a time keep a disk busy without thrashing it
    let results = par_map(paths, progress, |_| 512 << 20, |p| isolate(p, || f(p)));
    let mut batch = BatchResult { outputs: vec![], errors: vec![], pages: 0, bytes_before: 0, bytes_after: 0, note: None };
    let mut files = 0;
    for r in results {
        match r {
            Ok(c) => {
                batch.outputs.push(c.path);
                if let Some((before, after)) = c.sizes {
                    batch.bytes_before += before;
                    batch.bytes_after += after;
                }
                files += c.pages; // (the files extracted or converted, here)
            }
            Err(e) => batch.errors.push(e),
        }
    }
    batch.note = (files > 0).then(|| plural(files, "file"));
    batch
}

fn plural(n: usize, what: &str) -> String {
    if n == 1 { format!("1 {what}") } else { format!("{n} {what}s") }
}

/// Whether `path` already is a `target` archive
fn is_already(path: &Path, target: Target) -> bool {
    let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let ext = target.ext();
    name.ends_with(&format!(".{ext}"))
        || match target {
            Target::TarGz => name.ends_with(".tgz"),
            Target::TarXz => name.ends_with(".txz"),
            Target::TarZst => name.ends_with(".tzst"),
            Target::TarBz2 => name.ends_with(".tbz2") || name.ends_with(".tbz"),
            _ => false,
        }
}

// ─── Packing ───────────────────────────────────────────────────────────────

/// Everything dropped, in one archive next to the first item: `Photos.zip` for one
/// folder, `report.zip` for one file, `Archive.zip` for several (as macOS names them)
fn pack(
    paths: &[String],
    target: Target,
    out_dir: Option<&Path>,
    report: &(dyn Fn(usize, usize) + Sync),
    lock: Option<&str>,
) -> Result<BatchResult, String> {
    let roots: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
    let items = collect(&roots)?;
    let first = &roots[0];
    let dir = out_dir.map(Path::to_path_buf).unwrap_or_else(|| first.parent().unwrap_or(Path::new(".")).to_path_buf());
    let base = if roots.len() > 1 {
        "Archive".to_string()
    } else if first.is_dir() {
        file_name(first).to_string()
    } else {
        first.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Archive".into())
    };
    let output = named_output_path(&dir, &base, Some(target.ext()));

    let total: u64 = items.iter().map(|i| i.size).sum();
    let meter = Meter::new(total, report);
    write::write(&items, target, &output, &meter, lock)?;

    let files = items.iter().filter(|i| matches!(i.kind, write::ItemKind::File)).count();
    Ok(BatchResult {
        outputs: vec![output.to_string_lossy().into_owned()],
        errors: vec![],
        pages: 0,
        bytes_before: total,
        bytes_after: fs::metadata(&output).map(|m| m.len()).unwrap_or(0),
        note: Some(plural(files, "file")),
    })
}

// ─── Extracting ────────────────────────────────────────────────────────────

/// Extracts `archive` next to itself (or into `out_dir`)
fn extract_file(
    archive: &Path,
    out_dir: Option<&Path>,
    report: &(dyn Fn(usize, usize) + Sync),
    password: Option<&str>,
) -> Result<Converted, String> {
    let name = file_name(archive);
    let kind = sniff(archive).ok_or_else(|| format!("\"{name}\" is not an archive"))?;
    let dir = out_dir.map(Path::to_path_buf).unwrap_or_else(|| archive.parent().unwrap_or(Path::new(".")).to_path_buf());
    let size = fs::metadata(archive).map(|m| m.len()).unwrap_or(0);
    let meter = Meter::new(size, report);

    let mut staging = Staging::create(hidden_folder(&dir, &detect::stem(archive)))
        .map_err(|e| format!("\"{name}\": {e}"))?;
    let result = unpack(archive, kind, &mut staging, &meter, password).and_then(|()| place(&staging, &dir, &detect::stem(archive)));
    match result {
        Ok(output) => {
            let _ = fs::remove_dir(&staging.root);
            Ok(Converted { path: output.to_string_lossy().into_owned(), pages: staging.files, sizes: None, note: None })
        }
        Err(e) => {
            let _ = fs::remove_dir_all(&staging.root);
            Err(format!("\"{name}\" {e}"))
        }
    }
}

/// Extracts `archive` of `kind` into `staging`, with whichever reader handles it
fn unpack(archive: &Path, kind: Kind, staging: &mut Staging, meter: &Meter, password: Option<&str>) -> Result<(), String> {
    match kind {
        Kind::System => {
            system::extract(archive, &staging.root, password)?;
            // What bsdtar wrote: counted, and checked like our own (links pointing
            // outside the folder are removed)
            staging.files = audit(&staging.root, &staging.root);
            meter.complete();
        }
        _ => read::extract(archive, kind, staging, meter, password)?,
    }
    staging.finish();
    Ok(())
}

/// A hidden folder in `dir` to extract into, so nothing half-extracted is ever shown
fn hidden_folder(dir: &Path, stem: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    loop {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        // Names are limited to 255 bytes; the archive's own may already be that long
        let short: String = stem.chars().take(64).collect();
        let candidate = dir.join(format!(".{short}.flipfile-{}-{n}", std::process::id()));
        if !candidate.exists() {
            return candidate;
        }
    }
}

/// Moves what was extracted to where the user sees it: the one file or folder the
/// archive held, or a folder named after the archive holding everything
fn place(staging: &Staging, dir: &Path, stem: &str) -> Result<PathBuf, String> {
    let top: Vec<PathBuf> = fs::read_dir(&staging.root)
        .map_err(|e| format!("could not be extracted: {e}"))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    match top.as_slice() {
        [] => Err("is empty".into()),
        [one] if !one.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink()) => {
            let name = file_name(one);
            let output = if one.is_dir() {
                named_output_path(dir, name, None)
            } else {
                match name.rsplit_once('.') {
                    Some((base, ext)) if !base.is_empty() => named_output_path(dir, base, Some(ext)),
                    _ => named_output_path(dir, name, None),
                }
            };
            fs::rename(one, &output).map_err(|e| format!("could not be extracted: {e}"))?;
            Ok(output)
        }
        _ => {
            let output = named_output_path(dir, stem, None);
            fs::rename(&staging.root, &output).map_err(|e| format!("could not be extracted: {e}"))?;
            Ok(output)
        }
    }
}

/// Counts the files under `dir`, removing links that lead outside `root`, and lets the
/// user change and delete what came out (discs store everything read-only)
fn audit(dir: &Path, root: &Path) -> usize {
    let mut files = 0;
    writable(dir);
    let Ok(entries) = fs::read_dir(dir) else { return 0 };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = path.symlink_metadata() else { continue };
        if meta.file_type().is_symlink() {
            let inside = fs::canonicalize(&path).ok().zip(fs::canonicalize(root).ok()).is_some_and(|(to, root)| to.starts_with(root));
            if !inside {
                let _ = fs::remove_file(&path);
            }
        } else if meta.is_dir() {
            files += audit(&path, root);
        } else {
            writable(&path);
            files += 1;
        }
    }
    files
}

fn writable(path: &Path) {
    #[cfg(unix)]
    if let Ok(meta) = path.metadata() {
        use std::os::unix::fs::PermissionsExt;
        let mode = meta.permissions().mode();
        let wanted = mode | if meta.is_dir() { 0o700 } else { 0o600 };
        if wanted != mode {
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(wanted));
        }
    }
    #[cfg(not(unix))]
    if let Ok(meta) = path.metadata() {
        let mut permissions = meta.permissions();
        if permissions.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            permissions.set_readonly(false);
            let _ = fs::set_permissions(path, permissions);
        }
    }
}

// ─── Converting ────────────────────────────────────────────────────────────

/// `photos.rar` dropped on ZIP: `photos.zip` with the same contents, next to it
fn convert_archive(
    archive: &Path,
    target: Target,
    out_dir: Option<&Path>,
    report: &(dyn Fn(usize, usize) + Sync),
    password: Option<&str>,
    lock: Option<&str>,
) -> Result<Converted, String> {
    let name = file_name(archive);
    let kind = sniff(archive).ok_or_else(|| format!("\"{name}\" is not an archive"))?;
    let dir = out_dir.map(Path::to_path_buf).unwrap_or_else(|| archive.parent().unwrap_or(Path::new(".")).to_path_buf());
    let size = fs::metadata(archive).map(|m| m.len()).unwrap_or(0);

    // Extracted next to where the result goes (same disk, so the space check holds)
    let mut staging = Staging::create(hidden_folder(&dir, &detect::stem(archive))).map_err(|e| format!("\"{name}\": {e}"))?;
    let result = (|| {
        unpack(archive, kind, &mut staging, &Meter::part(size, (0, 400), report), password)?;
        let mut roots: Vec<PathBuf> = fs::read_dir(&staging.root)
            .map_err(|e| format!("could not be read: {e}"))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        roots.sort();
        if roots.is_empty() {
            return Err("is empty".to_string());
        }
        let items = collect(&roots)?;
        let total = items.iter().map(|i| i.size).sum();
        // A locked copy says so, next to the original it was made from
        let base = if lock.is_some() { format!("{}_locked", detect::stem(archive)) } else { detect::stem(archive) };
        let output = named_output_path(&dir, &base, Some(target.ext()));
        write::write(&items, target, &output, &Meter::part(total, (400, 1000), report), lock)?;
        Ok((output, items.iter().filter(|i| matches!(i.kind, write::ItemKind::File)).count()))
    })();
    let _ = fs::remove_dir_all(&staging.root);
    let (output, files) = result.map_err(|e| format!("\"{name}\" {e}"))?;
    let after = fs::metadata(&output).map(|m| m.len()).unwrap_or(0);
    Ok(Converted { path: output.to_string_lossy().into_owned(), pages: files, sizes: Some((size, after)), note: None })
}
