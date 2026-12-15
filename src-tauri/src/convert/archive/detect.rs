// What kind of archive a file is, from its first bytes: extensions lie (a .zip that is
// really a 7z, a .tar.gz saved as .tgz.zip) and downloads often lose them.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// An archive or compressed file flipfile can open
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Zip,
    SevenZ,
    /// A TAR without compression
    Tar,
    /// One compressed stream: a TAR inside (.tar.gz) or a single file (.log.gz)
    Gzip,
    Bzip2,
    Xz,
    Zstd,
    Lzip,
    /// Formats flipfile reads with the archiver the operating system ships with
    /// (RAR, ISO, CAB, XAR, CPIO, LHA, AR/DEB, .Z), see system.rs
    System,
}

/// The archive kind of `path`, or `None` for any other file (including a folder).
pub(super) fn sniff(path: &Path) -> Option<Kind> {
    let mut file = File::open(path).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut head = [0u8; 512];
    let n = read_full(&mut file, &mut head);
    let head = &head[..n];
    let starts = |magic: &[u8]| head.starts_with(magic);

    if starts(b"PK\x03\x04") || starts(b"PK\x05\x06") || starts(b"PK\x07\x08") {
        return Some(Kind::Zip);
    }
    if starts(b"7z\xBC\xAF\x27\x1C") {
        return Some(Kind::SevenZ);
    }
    if starts(b"\x1F\x8B\x08") {
        return Some(Kind::Gzip);
    }
    if head.len() >= 4 && starts(b"BZh") && (b'1'..=b'9').contains(&head[3]) {
        return Some(Kind::Bzip2);
    }
    if starts(b"\xFD7zXZ\x00") {
        return Some(Kind::Xz);
    }
    if starts(b"\x28\xB5\x2F\xFD") {
        return Some(Kind::Zstd);
    }
    if starts(b"LZIP") {
        return Some(Kind::Lzip);
    }
    if head.len() == 512 && is_tar_header(head) {
        return Some(Kind::Tar);
    }
    if is_system_format(head) || is_iso(&mut file) {
        return Some(Kind::System);
    }
    None
}

/// RAR, CAB, XAR, CPIO, LHA, AR (.deb), RPM and Unix compress (.Z): all read by libarchive
fn is_system_format(head: &[u8]) -> bool {
    let starts = |magic: &[u8]| head.starts_with(magic);
    starts(b"Rar!\x1A\x07")
        || starts(b"MSCF\0\0\0\0")
        || starts(b"xar!")
        || starts(b"070701")
        || starts(b"070702")
        || starts(b"070707")
        || starts(b"\xC7\x71")
        || starts(b"\x71\xC7")
        || starts(b"!<arch>\n")
        || starts(b"\xED\xAB\xEE\xDB")
        || starts(b"\x1F\x9D")
        || (head.len() >= 7 && head[2] == b'-' && head[3] == b'l' && matches!(head[4], b'h' | b'z') && head[6] == b'-')
}

/// ISO 9660 discs: "CD001" in the first volume descriptor, 32 KB in
fn is_iso(file: &mut File) -> bool {
    let mut id = [0u8; 5];
    file.seek(SeekFrom::Start(0x8001)).is_ok() && read_full(file, &mut id) == 5 && &id == b"CD001"
}

/// A TAR header block: its checksum (the sum of its bytes, with the checksum field
/// counted as spaces) matches the one it stores. This also finds old V7 archives, which
/// have no "ustar" magic.
pub(super) fn is_tar_header(block: &[u8]) -> bool {
    if block.len() < 512 || block[0] == 0 {
        return false;
    }
    let field = &block[148..156];
    let digits: String = field
        .iter()
        .map(|&b| b as char)
        .skip_while(|c| *c == ' ')
        .take_while(|c| ('0'..='7').contains(c))
        .collect();
    let Ok(stored) = u32::from_str_radix(&digits, 8) else {
        return false;
    };
    let sum: u32 = block[..512].iter().enumerate().map(|(i, &b)| if (148..156).contains(&i) { b' ' as u32 } else { b as u32 }).sum();
    sum == stored
}

pub(super) fn read_full(reader: &mut impl Read, buf: &mut [u8]) -> usize {
    let mut n = 0;
    while n < buf.len() {
        match reader.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    n
}

/// Extensions that name an archive. A Word file or an EPUB is a ZIP inside too, but
/// dropping one on ZIP means "put it in a ZIP", not "convert this archive". Comic books
/// (.cbz, .cbr, .cb7, .cbt) are archives of their pages, and convert like archives.
const ARCHIVE_EXTENSIONS: &[&str] = &[
    "zip", "zipx", "7z", "tar", "tgz", "taz", "gz", "gzip", "tbz", "tbz2", "tb2", "bz2", "bzip2", "txz", "xz", "tzst", "zst",
    "zstd", "lz", "tlz", "rar", "cab", "iso", "xar", "cpio", "lha", "lzh", "deb", "z", "cbz", "cbr", "cb7", "cbt",
];

/// Whether `path` is an archive by both its name and its contents
pub(super) fn is_archive_file(path: &Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
    ext.is_some_and(|e| ARCHIVE_EXTENSIONS.contains(&e.as_str())) && sniff(path).is_some()
}

/// The name an archive's contents get: `photos.tar.gz` -> `photos`, `notes.txt.gz` -> `notes.txt`
pub(super) fn stem(path: &Path) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Archive".into());
    let lower = name.to_ascii_lowercase();
    for ext in [
        ".tar.gz", ".tar.bz2", ".tar.xz", ".tar.zst", ".tar.lz", ".tar.z", ".tgz", ".taz", ".tbz2", ".tbz", ".tb2", ".txz",
        ".tzst", ".tlz", ".zip", ".zipx", ".7z", ".tar", ".gz", ".gzip", ".bz2", ".bzip2", ".xz", ".zst", ".zstd", ".lz", ".rar",
        ".cab", ".iso", ".xar", ".cpio", ".lha", ".lzh", ".deb", ".z",
    ] {
        if lower.len() > ext.len() && lower.ends_with(ext) {
            return name[..name.len() - ext.len()].to_string();
        }
    }
    match name.rfind('.') {
        Some(dot) if dot > 0 => name[..dot].to_string(),
        _ => name,
    }
}
