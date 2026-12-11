// Reading every archive flipfile opens itself into a `Staging` folder: ZIP, 7Z, TAR and
// the single-stream compressors (GZ, BZ2, XZ, ZST, LZ), with or without a TAR inside.

use std::fs::File;
use std::io::{BufReader, Cursor, Read};
use std::path::Path;
use std::time::SystemTime;

use super::clock::{self, Civil};
use super::detect::{is_tar_header, read_full, stem, Kind};
use super::staging::{read_err, Counted, Meter, Staging};
use super::{LOCKED, WRONG_PASSWORD};

/// Writes the contents of `archive` (of `kind`, not `System`) into `staging`
pub(super) fn extract(archive: &Path, kind: Kind, staging: &mut Staging, meter: &Meter, password: Option<&str>) -> Result<(), String> {
    let file = File::open(archive).map_err(read_err)?;
    match kind {
        Kind::Zip => zip(file, staging, meter, password),
        Kind::SevenZ => seven_z(file, staging, meter, password),
        Kind::Tar => tar(BufReader::with_capacity(1 << 20, Counted { inner: file, meter }), staging),
        Kind::Gzip | Kind::Bzip2 | Kind::Xz | Kind::Zstd | Kind::Lzip => {
            let reader = Counted { inner: BufReader::with_capacity(1 << 20, file), meter };
            let stream = decompressor(kind, reader)?;
            stream_or_tar(stream, &stem(archive), staging)
        }
        Kind::System => Err("needs the system archiver".into()),
    }
}

/// The decompressed contents of a single-stream file. Concatenated streams (what
/// parallel compressors such as pigz write) are read as one.
pub(super) fn decompressor<'a, R: Read + 'a>(kind: Kind, reader: R) -> Result<Box<dyn Read + 'a>, String> {
    Ok(match kind {
        Kind::Gzip => Box::new(flate2::read::MultiGzDecoder::new(reader)),
        Kind::Bzip2 => Box::new(bzip2::read::MultiBzDecoder::new(reader)),
        Kind::Xz => Box::new(lzma_rust2::XzReader::new(reader, true)),
        Kind::Lzip => Box::new(lzma_rust2::LzipReader::new(reader)),
        Kind::Zstd => {
            let mut decoder = zstd::Decoder::new(reader).map_err(read_err)?;
            // Archives made with --long use windows up to 2 GB
            decoder.window_log_max(31).map_err(read_err)?;
            Box::new(decoder)
        }
        _ => return Err("is not a compressed stream".into()),
    })
}

/// A compressed TAR (photos.tar.gz) or a single compressed file (server.log.gz)
fn stream_or_tar(mut stream: Box<dyn Read + '_>, name: &str, staging: &mut Staging) -> Result<(), String> {
    let mut head = vec![0u8; 512];
    let n = read_full(&mut stream, &mut head);
    head.truncate(n);
    let whole = Cursor::new(head.clone()).chain(stream);
    if is_tar_header(&head) {
        tar(whole, staging)
    } else {
        // A name without its compressor's extension; `name` already is one
        let mut whole = whole;
        staging.file(name, &mut whole, None, None)
    }
}

fn tar(reader: impl Read, staging: &mut Staging) -> Result<(), String> {
    use tar::EntryType;
    let mut archive = tar::Archive::new(reader);
    for entry in archive.entries().map_err(read_err)? {
        let mut entry = entry.map_err(read_err)?;
        let name = String::from_utf8_lossy(&entry.path_bytes()).into_owned();
        let header = entry.header();
        let modified = header.mtime().ok().map(|s| clock::from_unix(s as i64));
        let mode = header.mode().ok();
        match header.entry_type() {
            EntryType::Directory => staging.dir(&name, modified)?,
            EntryType::Symlink => {
                let target = entry.link_name_bytes().map(|t| String::from_utf8_lossy(&t).into_owned()).unwrap_or_default();
                staging.symlink(&name, &target)?;
            }
            EntryType::Link => {
                let target = entry.link_name_bytes().map(|t| String::from_utf8_lossy(&t).into_owned()).unwrap_or_default();
                staging.hard_link(&name, &target)?;
            }
            EntryType::Regular | EntryType::Continuous | EntryType::GNUSparse => {
                staging.file(&name, &mut entry, mode, modified)?;
            }
            // Devices and pipes mean nothing on another computer
            _ => {}
        }
    }
    Ok(())
}

fn zip(file: File, staging: &mut Staging, meter: &Meter, password: Option<&str>) -> Result<(), String> {
    let reader = Counted { inner: BufReader::with_capacity(1 << 20, file), meter };
    let mut archive = zip::ZipArchive::new(reader).map_err(zip_err)?;
    let total: u64 = (0..archive.len()).filter_map(|i| archive.by_index_raw(i).ok().map(|f| f.size())).sum();
    staging.check_size(total)?;
    for i in 0..archive.len() {
        let encrypted = archive.by_index_raw(i).map(|f| f.encrypted()).unwrap_or(false);
        let mut entry = match (encrypted, password) {
            (true, None) => return Err(LOCKED.into()),
            (true, Some(password)) => archive.by_index_decrypt(i, password.as_bytes()).map_err(|e| match e {
                zip::result::ZipError::InvalidPassword => WRONG_PASSWORD.to_string(),
                e => zip_err(e),
            })?,
            (false, _) => archive.by_index(i).map_err(zip_err)?,
        };
        let name = entry.name().map_err(zip_err)?.into_owned();
        let modified = zip_time(&entry);
        if entry.is_dir() {
            staging.dir(&name, modified)?;
        } else if entry.is_symlink() {
            let mut target = String::new();
            entry.by_ref().take(64 * 1024).read_to_string(&mut target).map_err(read_err)?;
            staging.symlink(&name, &target)?;
        } else {
            let mode = entry.unix_mode();
            staging.file(&name, &mut entry, mode, modified).map_err(|e| {
                // The zip crate reports a bad checksum as an I/O error
                // (with an old ZipCrypto password, also what a wrong one gives)
                if e.contains("Invalid checksum") {
                    if encrypted { WRONG_PASSWORD.into() } else { "is damaged (a file inside fails its checksum)".into() }
                } else {
                    e
                }
            })?;
        }
    }
    Ok(())
}

/// When a ZIP entry was last changed: from the Unix time most tools add next to the
/// MS-DOS date (which has no time zone and only even seconds), else from that date
fn zip_time<R: Read>(entry: &zip::read::ZipFile<'_, R>) -> Option<SystemTime> {
    for field in entry.extra_data_fields() {
        if let zip::extra_fields::ExtraField::ExtendedTimestamp(ts) = field
            && let Some(seconds) = ts.mod_time()
        {
            return Some(clock::from_unix(seconds as i64));
        }
    }
    let dos = entry.last_modified()?;
    clock::from_local(Civil {
        year: dos.year() as i32,
        month: dos.month(),
        day: dos.day(),
        hour: dos.hour(),
        minute: dos.minute(),
        second: dos.second(),
    })
}

fn zip_err(e: zip::result::ZipError) -> String {
    match e {
        zip::result::ZipError::UnsupportedArchive(what) if what.contains("assword") || what.contains("ncrypt") => {
            "is password-protected".into()
        }
        zip::result::ZipError::UnsupportedArchive(what) => format!("uses a ZIP feature flipfile can't read ({what})"),
        zip::result::ZipError::Io(e) => read_err(e),
        e => format!("is damaged or incomplete ({e})"),
    }
}

/// The memory a 7z archive may ask for to be decoded (its dictionary): 7-Zip's own
/// "Ultra" needs 64 MB per stream, the largest dictionary it offers is 1.5 GB
const SEVEN_Z_MEMORY_KB: usize = 2 * 1024 * 1024;

fn seven_z(file: File, staging: &mut Staging, meter: &Meter, password: Option<&str>) -> Result<(), String> {
    use sevenz_rust2::{ArchiveReader, Password};
    let reader = Counted { inner: BufReader::with_capacity(1 << 20, file), meter };
    let key = password.map_or_else(Password::empty, Password::new);
    let wrong = |e| if password.is_some() { seven_z_wrong(e) } else { seven_z_err(e) };
    let mut archive = ArchiveReader::new_with_memory_limit(reader, key, SEVEN_Z_MEMORY_KB).map_err(wrong)?;
    let total: u64 = archive.archive().files.iter().map(|f| f.size()).sum();
    staging.check_size(total)?;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()) as u32;
    archive.set_thread_count(threads);

    let mut failure: Option<String> = None;
    let result = archive.for_each_entries(|entry, data| {
        if entry.is_anti_item() {
            return Ok(true);
        }
        let modified = entry.has_last_modified_date.then(|| SystemTime::from(entry.last_modified_date()));
        // 7-Zip on Unix keeps the file's mode in the high bits of its attributes
        let mode = (entry.has_windows_attributes && entry.windows_attributes() & 0x8000 != 0).then(|| entry.windows_attributes() >> 16);
        let step = if entry.is_directory() {
            staging.dir(entry.name(), modified)
        } else if mode.is_some_and(|m| m & 0o170000 == 0o120000) {
            let mut target = String::new();
            match data.take(64 * 1024).read_to_string(&mut target) {
                Ok(_) => staging.symlink(entry.name(), &target),
                Err(e) => Err(read_err(e)),
            }
        } else {
            staging.file(entry.name(), data, mode, modified)
        };
        match step {
            Ok(()) => Ok(true),
            Err(e) => {
                failure = Some(e);
                Ok(false)
            }
        }
    });
    if let Some(e) = failure {
        return Err(e);
    }
    result.map_err(wrong)
}

/// With a password given, a failure to decode means it was the wrong one
fn seven_z_wrong(e: sevenz_rust2::Error) -> String {
    use sevenz_rust2::Error;
    match e {
        Error::PasswordRequired | Error::MaybeBadPassword(_) | Error::ChecksumVerificationFailed | Error::NextHeaderCrcMismatch => {
            WRONG_PASSWORD.into()
        }
        e => match seven_z_err(e) {
            text if text.contains("damaged") || text.contains("password") => WRONG_PASSWORD.into(),
            text => text,
        },
    }
}

fn seven_z_err(e: sevenz_rust2::Error) -> String {
    use sevenz_rust2::Error;
    match e {
        Error::PasswordRequired | Error::MaybeBadPassword(_) => LOCKED.into(),
        Error::UnsupportedCompressionMethod(method) => format!("uses a compression flipfile can't read ({method})"),
        Error::Io(e, _) => read_err(e),
        Error::MaxMemLimited { .. } => "needs more memory to open than flipfile allows".into(),
        e => {
            let text = e.to_string();
            if text.to_lowercase().contains("password") {
                "is password-protected".into()
            } else {
                format!("is damaged or incomplete ({text})")
            }
        }
    }
}
