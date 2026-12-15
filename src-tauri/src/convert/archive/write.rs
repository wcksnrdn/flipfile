// Writing archives from files and folders on disk: ZIP (every file compressed on its
// own core), 7Z (LZMA2, solid, on every core) and TAR with GZ, XZ, ZST or BZ2 around it.
//
// What goes in is what was dropped, with folders' own structure, modification times,
// permissions (executables stay executable) and symbolic links (stored as links, not
// followed). Files that only matter to the computer they're on (.DS_Store, Thumbs.db)
// are left out of folders.

use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::SystemTime;

use super::clock;
use super::staging::{is_junk, Counted, Meter};

/// The archive formats flipfile writes
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    Zip,
    /// A comic book: a ZIP of its pages under the name comic readers look for
    Cbz,
    SevenZ,
    Tar,
    TarGz,
    TarXz,
    TarZst,
    TarBz2,
}

impl Target {
    pub(crate) fn from_format(format: &str) -> Option<Target> {
        Some(match format {
            "zip" | "zip-lock" => Target::Zip,
            "cbz" => Target::Cbz,
            "7z" | "7z-lock" => Target::SevenZ,
            "tar" => Target::Tar,
            "tar-gz" => Target::TarGz,
            "tar-xz" => Target::TarXz,
            "tar-zst" => Target::TarZst,
            "tar-bz2" => Target::TarBz2,
            _ => return None,
        })
    }

    pub(crate) fn ext(self) -> &'static str {
        match self {
            Target::Zip => "zip",
            Target::Cbz => "cbz",
            Target::SevenZ => "7z",
            Target::Tar => "tar",
            Target::TarGz => "tar.gz",
            Target::TarXz => "tar.xz",
            Target::TarZst => "tar.zst",
            Target::TarBz2 => "tar.bz2",
        }
    }
}

#[derive(Debug)]
pub(crate) enum ItemKind {
    File,
    Dir,
    Link(PathBuf),
}

/// One file, folder or link going into an archive
#[derive(Debug)]
pub(crate) struct Item {
    pub(crate) source: PathBuf,
    /// Its path inside the archive, folders separated by `/`
    pub(crate) name: String,
    pub(crate) kind: ItemKind,
    pub(crate) size: u64,
    pub(crate) modified: Option<SystemTime>,
    pub(crate) mode: u32,
}

/// Everything under `roots`, in a stable order: each root at the top of the archive
/// (two roots of the same name get " 2" added), folders followed by their contents.
pub(crate) fn collect(roots: &[PathBuf]) -> Result<Vec<Item>, String> {
    let mut items = Vec::new();
    let mut taken = std::collections::HashSet::new();
    for root in roots {
        let base = root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "item".into());
        let mut name = base.clone();
        let mut n = 2;
        while !taken.insert(name.to_lowercase()) {
            name = match base.rfind('.') {
                Some(dot) if dot > 0 && root.is_file() => format!("{} {n}{}", &base[..dot], &base[dot..]),
                _ => format!("{base} {n}"),
            };
            n += 1;
        }
        // A link dropped on its own stands for what it points to
        let root = if root.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink()) {
            fs::canonicalize(root).unwrap_or_else(|_| root.clone())
        } else {
            root.clone()
        };
        walk(&root, name, &mut items)?;
    }
    Ok(items)
}

fn walk(path: &Path, name: String, items: &mut Vec<Item>) -> Result<(), String> {
    let display = || path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let meta = fs::symlink_metadata(path).map_err(|e| format!("\"{}\" could not be read: {e}", display()))?;
    let modified = meta.modified().ok();
    #[cfg(unix)]
    let mode = std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o7777;
    #[cfg(not(unix))]
    let mode = if meta.is_dir() { 0o755 } else if meta.permissions().readonly() { 0o444 } else { 0o644 };

    if meta.file_type().is_symlink() {
        let target = fs::read_link(path).map_err(|e| format!("\"{}\" could not be read: {e}", display()))?;
        items.push(Item { source: path.into(), name, kind: ItemKind::Link(target), size: 0, modified, mode: 0o777 });
    } else if meta.is_dir() {
        items.push(Item { source: path.into(), name: name.clone(), kind: ItemKind::Dir, size: 0, modified, mode });
        let mut children: Vec<_> = fs::read_dir(path)
            .map_err(|e| format!("\"{}\" could not be read: {e}", display()))?
            .filter_map(|e| e.ok())
            .collect();
        children.sort_by(|a, b| natural_cmp(&a.file_name().to_string_lossy(), &b.file_name().to_string_lossy()));
        for child in children {
            let child_path = child.path();
            if is_junk(Path::new(&child.file_name())) || child.file_name().to_string_lossy().starts_with("._") {
                continue;
            }
            walk(&child_path, format!("{name}/{}", child.file_name().to_string_lossy()), items)?;
        }
    } else if meta.is_file() {
        items.push(Item { source: path.into(), name, kind: ItemKind::File, size: meta.len(), modified, mode });
    }
    // Sockets, pipes and devices can't be archived
    Ok(())
}

/// Names in the order Finder and Explorer show them: `file2` before `file10`, case
/// ignored first (that order also keeps similar files together, which compresses better)
pub(crate) fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return a.cmp(b),
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let take = |it: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut digits = String::new();
                    while let Some(c) = it.peek().copied().filter(char::is_ascii_digit) {
                        digits.push(c);
                        it.next();
                    }
                    digits
                };
                let (m, n) = (take(&mut x), take(&mut y));
                let (mt, nt) = (m.trim_start_matches('0'), n.trim_start_matches('0'));
                let order = mt.len().cmp(&nt.len()).then_with(|| mt.cmp(nt)).then_with(|| m.len().cmp(&n.len()));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(c), Some(d)) => {
                let order = c.to_lowercase().cmp(d.to_lowercase());
                if order != Ordering::Equal {
                    return order;
                }
                x.next();
                y.next();
            }
        }
    }
}

/// Writes `items` into a new archive at `output`. On failure nothing is left behind.
pub(crate) fn write(items: &[Item], target: Target, output: &Path, meter: &Meter, password: Option<&str>) -> Result<(), String> {
    let file = File::create(output).map_err(|e| format!("Could not save: {e}"))?;
    let out = BufWriter::with_capacity(1 << 20, file);
    let result = match target {
        Target::Zip | Target::Cbz => write_zip(items, out, meter, password),
        Target::SevenZ => write_7z(items, out, meter, password),
        _ => write_tar(items, target, out, meter),
    };
    if result.is_err() {
        let _ = fs::remove_file(output);
    }
    result
}

fn open_err(item: &Item) -> impl Fn(io::Error) -> String + '_ {
    move |e| format!("\"{}\" could not be read: {e}", item.name.rsplit('/').next().unwrap_or(&item.name))
}

// ─── ZIP ───────────────────────────────────────────────────────────────────

/// Files this large are compressed straight into the archive; smaller ones in memory,
/// many at once
const ZIP_IN_MEMORY: u64 = 32 << 20;
/// How much is compressed in memory before it is written out
const ZIP_BATCH: u64 = 256 << 20;

/// Formats that are compressed already: storing them as they are is as small and
/// much faster
fn is_compressed(name: &str) -> bool {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    matches!(
        ext.as_str(),
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "heic" | "heif" | "avif" | "jxl" | "mp4" | "m4v" | "mov" | "mkv" | "webm"
            | "avi" | "mp3" | "m4a" | "aac" | "ogg" | "oga" | "opus" | "flac" | "wma" | "wmv" | "zip" | "7z" | "rar" | "gz" | "tgz"
            | "bz2" | "xz" | "txz" | "zst" | "lz" | "docx" | "xlsx" | "pptx" | "odt" | "ods" | "odp" | "epub" | "jar" | "apk"
            | "ipa" | "woff" | "woff2" | "dmg" | "3gp"
    )
}

fn zip_options(item: &Item) -> zip::write::FullFileOptions<'static, 'static> {
    use zip::write::{FileOptions, FullFileOptions};
    use zip::CompressionMethod;
    let stored = matches!(item.kind, ItemKind::File) && (item.size == 0 || is_compressed(&item.name));
    let mut options: FullFileOptions = FileOptions::default()
        .compression_method(if stored { CompressionMethod::Stored } else { CompressionMethod::Deflated })
        .compression_level(if stored { None } else { Some(9) })
        .unix_permissions(item.mode)
        .large_file(item.size >= u32::MAX as u64);
    if let Some(time) = item.modified {
        // The MS-DOS date every unzipper reads, in local time, and the exact time in UTC
        // for those that read it (macOS, 7-Zip, Info-ZIP)
        if let Some(c) = clock::to_local(time)
            && let Ok(dos) = zip::DateTime::from_date_and_time(c.year.clamp(1980, 2107) as u16, c.month, c.day, c.hour, c.minute, c.second)
        {
            options = options.last_modified_time(dos);
        }
        let seconds = clock::to_unix(time);
        if (0..=u32::MAX as i64).contains(&seconds)
            && let Ok(with_time) = options.clone().with_extended_timestamp(Some(seconds as u32), None, None)
        {
            options = with_time;
        }
    }
    options
}

fn write_zip<W: Write + Seek>(items: &[Item], out: W, meter: &Meter, password: Option<&str>) -> Result<(), String> {
    let mut zip = zip::ZipWriter::new(out);
    let zip_err = |e: zip::result::ZipError| format!("Could not save: {e}");
    if let Some(password) = password {
        // Every file encrypted with AES-256 (WinZip's scheme, which 7-Zip, WinRAR, Keka and
        // flipfile open); encryption happens as it is written, so one file at a time
        for item in items {
            match &item.kind {
                ItemKind::Dir => zip.add_directory(format!("{}/", item.name), zip_options(item)).map_err(zip_err)?,
                ItemKind::Link(target) => {
                    let target = target.to_string_lossy().replace('\\', "/");
                    zip.add_symlink(&item.name, target, zip_options(item)).map_err(zip_err)?;
                }
                ItemKind::File => {
                    let file = File::open(&item.source).map_err(open_err(item))?;
                    let options = zip_options(item).with_aes_encryption(zip::AesMode::Aes256, password);
                    zip.start_file(&item.name, options).map_err(zip_err)?;
                    io::copy(&mut Counted { inner: file, meter }, &mut zip).map_err(open_err(item))?;
                }
            }
        }
        zip.finish().map_err(zip_err)?.flush().map_err(|e| format!("Could not save: {e}"))?;
        return Ok(());
    }
    let mut i = 0;
    while i < items.len() {
        let item = &items[i];
        match &item.kind {
            ItemKind::Dir => {
                zip.add_directory(format!("{}/", item.name), zip_options(item)).map_err(zip_err)?;
                i += 1;
            }
            ItemKind::Link(target) => {
                let target = target.to_string_lossy().replace('\\', "/");
                zip.add_symlink(&item.name, target, zip_options(item)).map_err(zip_err)?;
                i += 1;
            }
            ItemKind::File if item.size > ZIP_IN_MEMORY => {
                let file = File::open(&item.source).map_err(open_err(item))?;
                zip.start_file(&item.name, zip_options(item)).map_err(zip_err)?;
                io::copy(&mut Counted { inner: file, meter }, &mut zip).map_err(open_err(item))?;
                i += 1;
            }
            ItemKind::File => {
                // A run of small files, compressed together on every core
                let mut end = i;
                let mut bytes = 0;
                while end < items.len() && matches!(items[end].kind, ItemKind::File) && items[end].size <= ZIP_IN_MEMORY && bytes < ZIP_BATCH {
                    bytes += items[end].size;
                    end += 1;
                }
                for prepared in compress_many(&items[i..end], meter)? {
                    zip.add_prepared_file(prepared).map_err(zip_err)?;
                }
                i = end;
            }
        }
    }
    zip.finish().map_err(zip_err)?.flush().map_err(|e| format!("Could not save: {e}"))?;
    Ok(())
}

/// Compresses files on every core, returned in their order
fn compress_many(items: &[Item], meter: &Meter) -> Result<Vec<zip::PreparedZipFile>, String> {
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<Result<zip::PreparedZipFile, String>>>> = Mutex::new((0..items.len()).map(|_| None).collect());
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get()).min(items.len()).max(1);
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= items.len() {
                    break;
                }
                let result = compress_one(&items[i], meter);
                results.lock().unwrap()[i] = Some(result);
            });
        }
    });
    results.into_inner().unwrap().into_iter().map(|r| r.unwrap()).collect()
}

fn compress_one(item: &Item, meter: &Meter) -> Result<zip::PreparedZipFile, String> {
    let data = fs::read(&item.source).map_err(open_err(item))?;
    meter.add(data.len() as u64);
    let build = |options| -> Result<zip::PreparedZipFile, String> {
        let mut builder = zip::write::ZipFileBuilder::new(&item.name, options).map_err(|e| format!("Could not save: {e}"))?;
        builder.write_all(&data).map_err(|e| format!("Could not save: {e}"))?;
        builder.finish().map_err(|e| format!("Could not save: {e}"))
    };
    let options = zip_options(item);
    let prepared = build(options.clone())?;
    // Data that doesn't compress (random, encrypted) is stored as it is
    if prepared.compressed_size() >= prepared.uncompressed_size() && prepared.uncompressed_size() > 0 {
        return build(options.compression_method(zip::CompressionMethod::Stored).compression_level(None));
    }
    Ok(prepared)
}

// ─── 7Z ────────────────────────────────────────────────────────────────────

fn write_7z<W: Write + Seek>(items: &[Item], out: W, meter: &Meter, password: Option<&str>) -> Result<(), String> {
    use sevenz_rust2::encoder_options::{AesEncoderOptions, EncoderOptions, Lzma2Options};
    use sevenz_rust2::{ArchiveEntry, ArchiveWriter, EncoderConfiguration, EncoderMethod, NtTime, Password, SourceReader};

    let err = |e: sevenz_rust2::Error| format!("Could not save: {e}");
    let mut sz = ArchiveWriter::new(out).map_err(err)?;
    // With a password, everything is AES-256 encrypted, the list of names too (7-Zip's
    // "Encrypt file names"); without one there is nothing to hide
    sz.set_encrypt_header(password.is_some());
    let aes = || password.map(|p| EncoderConfiguration::from(AesEncoderOptions::new(Password::new(p))));
    let methods = |inner: EncoderConfiguration| match aes() {
        Some(aes) => vec![aes, inner],
        None => vec![inner],
    };
    sz.set_content_methods(methods(EncoderConfiguration::new(EncoderMethod::LZMA2)));

    let entry_for = |item: &Item| {
        let mut entry = match item.kind {
            ItemKind::Dir => ArchiveEntry::new_directory(&item.name),
            _ => ArchiveEntry::new_file(&item.name),
        };
        if let Some(time) = item.modified.and_then(|t| NtTime::try_from(t).ok()) {
            entry.last_modified_date = time;
            entry.has_last_modified_date = true;
        }
        // The DOS attributes 7-Zip shows, and the Unix mode in the high bits, as 7-Zip
        // writes them on Unix
        let (dos, kind) = match item.kind {
            ItemKind::Dir => (0x10, 0o040000),
            ItemKind::Link(_) => (0x20, 0o120000),
            ItemKind::File => (0x20, 0o100000),
        };
        entry.has_windows_attributes = true;
        entry.windows_attributes = dos | 0x8000 | ((kind | item.mode) << 16);
        entry
    };

    // Folders, empty files and links first (no data, or a link's target as its data)
    for item in items {
        match &item.kind {
            ItemKind::File if item.size > 0 => {}
            ItemKind::Link(target) => {
                let target = target.to_string_lossy().replace('\\', "/").into_bytes();
                sz.push_archive_entry(entry_for(item), Some(io::Cursor::new(target))).map_err(err)?;
            }
            _ => {
                sz.push_archive_entry::<File>(entry_for(item), None).map_err(err)?;
            }
        }
    }

    // Files in two solid blocks: what compresses (LZMA2 on every core), and what is
    // compressed already (stored: LZMA2 would spend minutes to gain nothing)
    let files: Vec<&Item> = items.iter().filter(|i| matches!(i.kind, ItemKind::File) && i.size > 0).collect();
    let (packed, stored): (Vec<&Item>, Vec<&Item>) = files.into_iter().partition(|i| !is_compressed(&i.name));
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8) as u32;
    let lzma2 = |total: u64| {
        // Level 6 (8 MB dictionary), split into chunks so every core has one: about
        // 7-Zip's own "Normal", several times faster
        let chunk = (32u64 << 20).max(total.div_ceil(threads as u64)).min(128 << 20);
        let threads = total.div_ceil(chunk).clamp(1, threads as u64) as u32;
        let options = if threads == 1 { Lzma2Options::from_level(6) } else { Lzma2Options::from_level_mt(6, threads, chunk) };
        EncoderConfiguration::new(EncoderMethod::LZMA2).with_options(EncoderOptions::Lzma2(options))
    };
    for (group, compress) in [(packed, true), (stored, false)] {
        if group.is_empty() {
            continue;
        }
        let total: u64 = group.iter().map(|i| i.size).sum();
        let config = if compress { lzma2(total) } else { EncoderConfiguration::new(EncoderMethod::COPY) };
        sz.set_content_methods(methods(config));
        let entries: Vec<ArchiveEntry> = group.iter().map(|i| entry_for(i)).collect();
        let readers: Vec<SourceReader<Lazy>> =
            group.iter().map(|i| SourceReader::new(Lazy { path: i.source.clone(), file: None, done: false, meter })).collect();
        sz.push_archive_entries(entries, readers).map_err(err)?;
    }
    sz.finish().map_err(|e| format!("Could not save: {e}"))?.flush().map_err(|e| format!("Could not save: {e}"))?;
    Ok(())
}

/// A file opened only when its turn comes, so thousands of files don't hold thousands
/// of handles
struct Lazy<'m, 'a> {
    path: PathBuf,
    file: Option<File>,
    done: bool,
    meter: &'m Meter<'a>,
}

impl Read for Lazy<'_, '_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.done {
            return Ok(0);
        }
        if self.file.is_none() {
            self.file = Some(File::open(&self.path).map_err(|e| {
                let name = self.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                io::Error::new(e.kind(), format!("\"{name}\" could not be read: {e}"))
            })?);
        }
        let n = self.file.as_mut().unwrap().read(buf)?;
        self.meter.add(n as u64);
        if n == 0 {
            self.file = None;
            self.done = true;
        }
        Ok(n)
    }
}

// ─── TAR ───────────────────────────────────────────────────────────────────

/// A compressor around the TAR stream that must be told when it ends
trait Finish: Write {
    fn done(self: Box<Self>) -> io::Result<()>;
}

impl<W: Write> Finish for BufWriter<W> {
    fn done(mut self: Box<Self>) -> io::Result<()> {
        self.flush()
    }
}

impl<W: Write> Finish for flate2::write::GzEncoder<W> {
    fn done(self: Box<Self>) -> io::Result<()> {
        self.finish()?.flush()
    }
}

impl<W: Write> Finish for bzip2::write::BzEncoder<W> {
    fn done(self: Box<Self>) -> io::Result<()> {
        self.finish()?.flush()
    }
}

impl<W: Write> Finish for zstd::Encoder<'static, W> {
    fn done(self: Box<Self>) -> io::Result<()> {
        self.finish()?.flush()
    }
}

impl<W: Write> Finish for lzma_rust2::XzWriterMt<W> {
    fn done(self: Box<Self>) -> io::Result<()> {
        self.finish()?.flush()
    }
}

fn write_tar<W: Write + 'static>(items: &[Item], target: Target, out: W, meter: &Meter) -> Result<(), String> {
    let save = |e: io::Error| format!("Could not save: {e}");
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as u32;
    let total: u64 = items.iter().map(|i| i.size).sum();
    let stream: Box<dyn Finish> = match target {
        Target::Tar => Box::new(BufWriter::new(out)),
        // Level 6, gzip's own default: level 9 is 2-3x slower for under 1% smaller
        Target::TarGz => Box::new(flate2::write::GzEncoder::new(out, flate2::Compression::new(6))),
        Target::TarBz2 => Box::new(bzip2::write::BzEncoder::new(out, bzip2::Compression::best())),
        Target::TarZst => {
            // Level 12: close to xz's size at many times its speed, on every core
            let mut encoder = zstd::Encoder::new(out, 12).map_err(save)?;
            encoder.multithread(cores).map_err(save)?;
            encoder.include_checksum(true).map_err(save)?;
            encoder.set_pledged_src_size(None).map_err(save)?;
            Box::new(encoder)
        }
        Target::TarXz => {
            // xz's default level 6 (8 MB dictionary) in independent blocks, one per core
            let mut options = lzma_rust2::XzOptions::with_preset(6);
            let block = (8u64 << 20).max(total.div_ceil(cores as u64)).min(128 << 20);
            options.set_block_size(std::num::NonZeroU64::new(block));
            Box::new(lzma_rust2::XzWriterMt::new(out, options, cores.min(total.div_ceil(block).max(1) as u32)).map_err(save)?)
        }
        _ => unreachable!(),
    };

    let mut builder = tar::Builder::new(stream);
    for item in items {
        let mut header = tar::Header::new_gnu();
        header.set_mode(item.mode);
        header.set_mtime(item.modified.map_or(0, |t| clock::to_unix(t).max(0) as u64));
        header.set_uid(0);
        header.set_gid(0);
        match &item.kind {
            ItemKind::Dir => {
                header.set_entry_type(tar::EntryType::Directory);
                header.set_size(0);
                builder.append_data(&mut header, format!("{}/", item.name), io::empty()).map_err(save)?;
            }
            ItemKind::Link(target) => {
                header.set_entry_type(tar::EntryType::Symlink);
                header.set_size(0);
                builder.append_link(&mut header, &item.name, target).map_err(save)?;
            }
            ItemKind::File => {
                let file = File::open(&item.source).map_err(open_err(item))?;
                // The size read now: a file that grows while it is archived must not
                // spill into the next entry
                let size = file.metadata().map(|m| m.len()).unwrap_or(item.size);
                header.set_entry_type(tar::EntryType::Regular);
                header.set_size(size);
                let reader = Counted { inner: file, meter }.take(size);
                builder.append_data(&mut header, &item.name, Padded { inner: reader, left: size }).map_err(open_err(item))?;
            }
        }
    }
    builder.into_inner().map_err(save)?.done().map_err(save)?;
    Ok(())
}

/// A file that shrank while it was archived still fills the size its header promised
struct Padded<R> {
    inner: R,
    left: u64,
}

impl<R: Read> Read for Padded<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.left == 0 {
            return Ok(0);
        }
        let want = buf.len().min(self.left as usize);
        let mut n = self.inner.read(&mut buf[..want])?;
        if n == 0 {
            buf[..want].fill(0);
            n = want;
        }
        self.left -= n as u64;
        Ok(n)
    }
}
