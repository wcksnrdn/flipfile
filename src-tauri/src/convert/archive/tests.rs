use super::*;
use std::fs::File;
use std::io::{Read, Write};
use std::time::{Duration, UNIX_EPOCH};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("flipfile-archive-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn quiet() -> Channel<Progress> {
    Channel::new(|_| Ok(()))
}

fn drop_on(paths: &[&Path], format: &str) -> BatchResult {
    let paths: Vec<String> = paths.iter().map(|p| p.to_string_lossy().into_owned()).collect();
    run(&paths, format, None, &quiet(), None).unwrap()
}

fn mtime(path: &Path) -> u64 {
    fs::symlink_metadata(path).unwrap().modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

const WHEN: u64 = 1_600_000_000; // 2020-09-13

/// A folder with what real folders hold: nested folders, an empty one, Unicode names,
/// an executable, a link, an empty file, compressible and incompressible data, and junk
fn sample_folder(dir: &Path) -> PathBuf {
    let root = dir.join("Project Files");
    fs::create_dir_all(root.join("docs/nested")).unwrap();
    fs::create_dir_all(root.join("empty")).unwrap();
    fs::write(root.join("readme.txt"), "hello archive\n".repeat(5000)).unwrap();
    fs::write(root.join("docs/laporan keuangan – 2026 ✓.md"), "# Laporan\n").unwrap();
    fs::write(root.join("docs/nested/empty.dat"), b"").unwrap();
    let noise: Vec<u8> = (0..300_000u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
    fs::write(root.join("photo.jpg"), &noise).unwrap();
    fs::write(root.join("big.bin"), vec![7u8; 40 << 20]).unwrap(); // past ZIP_IN_MEMORY
    fs::write(root.join("run.sh"), "#!/bin/sh\necho hi\n").unwrap();
    fs::write(root.join(".DS_Store"), b"junk").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(root.join("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
        std::os::unix::fs::symlink("readme.txt", root.join("link-to-readme")).unwrap();
    }
    let when = UNIX_EPOCH + Duration::from_secs(WHEN);
    File::options().write(true).open(root.join("readme.txt")).unwrap().set_modified(when).unwrap();
    root
}

/// Checks that `out` holds what `sample_folder` made (without its junk)
fn assert_same_tree(out: &Path) {
    assert_eq!(fs::read_to_string(out.join("readme.txt")).unwrap(), "hello archive\n".repeat(5000));
    assert_eq!(fs::read_to_string(out.join("docs/laporan keuangan – 2026 ✓.md")).unwrap(), "# Laporan\n");
    assert_eq!(fs::read(out.join("docs/nested/empty.dat")).unwrap().len(), 0);
    assert!(out.join("empty").is_dir());
    assert_eq!(fs::read(out.join("photo.jpg")).unwrap().len(), 300_000);
    assert_eq!(fs::read(out.join("big.bin")).unwrap(), vec![7u8; 40 << 20]);
    assert!(!out.join(".DS_Store").exists(), "junk left out");
    // Times survive to the second (ZIP's own dates only to two seconds; ours add the exact one)
    assert_eq!(mtime(&out.join("readme.txt")), WHEN);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(out.join("run.sh")).unwrap().permissions().mode() & 0o111, 0o111, "still executable");
        assert_eq!(fs::read_link(out.join("link-to-readme")).unwrap(), Path::new("readme.txt"));
    }
}

#[test]
fn every_format_round_trips_a_folder() {
    let dir = temp_dir("round-trip");
    let folder = sample_folder(&dir);
    for format in ["zip", "7z", "tar", "tar-gz", "tar-xz", "tar-zst", "tar-bz2"] {
        let packed = drop_on(&[&folder], format);
        assert!(packed.errors.is_empty(), "{format}: {:?}", packed.errors);
        let archive = PathBuf::from(&packed.outputs[0]);
        let ext = Target::from_format(format).unwrap().ext();
        assert_eq!(file_name(&archive), format!("Project Files.{ext}"));
        assert!(format == "tar" || packed.bytes_after < packed.bytes_before / 10, "{format} compresses: {} -> {}", packed.bytes_before, packed.bytes_after);
        assert_eq!(packed.note.as_deref(), Some("6 files"));

        // Out next to the archive: the archive holds one folder, so that folder comes
        // out (numbered, since the original is still there)
        let unpacked = drop_on(&[&archive], EXTRACT);
        assert!(unpacked.errors.is_empty(), "{format}: {:?}", unpacked.errors);
        let out = PathBuf::from(&unpacked.outputs[0]);
        assert_eq!(file_name(&out), "Project Files_2", "{format}");
        assert_same_tree(&out);
        assert_eq!(unpacked.note.as_deref(), Some("6 files"), "{format}");
        fs::remove_dir_all(&out).unwrap();
        fs::remove_file(&archive).unwrap();
    }
    // Nothing half-made is left behind
    let left: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(left, vec![std::ffi::OsString::from("Project Files")]);
}

#[test]
fn several_items_go_into_one_archive() {
    let dir = temp_dir("several");
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::create_dir_all(dir.join("b")).unwrap();
    fs::write(dir.join("a/notes.txt"), "first").unwrap();
    fs::write(dir.join("b/notes.txt"), "second").unwrap();
    fs::write(dir.join("photo.png"), "png").unwrap();
    let packed = drop_on(&[&dir.join("a/notes.txt"), &dir.join("b/notes.txt"), &dir.join("photo.png")], "zip");
    let archive = PathBuf::from(&packed.outputs[0]);
    assert_eq!(archive, dir.join("a/Archive.zip"));

    let out = PathBuf::from(&drop_on(&[&archive], EXTRACT).outputs[0]);
    assert_eq!(out, dir.join("a/Archive"));
    // The same name twice: the second one is numbered, nothing is overwritten
    assert_eq!(fs::read_to_string(out.join("notes.txt")).unwrap(), "first");
    assert_eq!(fs::read_to_string(out.join("notes 2.txt")).unwrap(), "second");
    assert_eq!(fs::read_to_string(out.join("photo.png")).unwrap(), "png");
}

#[test]
fn a_single_file_archive_gives_back_the_file() {
    let dir = temp_dir("single");
    fs::write(dir.join("report.pdf"), "%PDF-1.7 fake").unwrap();
    let packed = drop_on(&[&dir.join("report.pdf")], "7z");
    assert_eq!(PathBuf::from(&packed.outputs[0]), dir.join("report.7z"));
    fs::rename(dir.join("report.pdf"), dir.join("original.pdf")).unwrap();
    let out = drop_on(&[&dir.join("report.7z")], EXTRACT);
    assert_eq!(PathBuf::from(&out.outputs[0]), dir.join("report.pdf"));
    assert_eq!(fs::read_to_string(dir.join("report.pdf")).unwrap(), "%PDF-1.7 fake");
    // Again: numbered, never overwritten
    let again = drop_on(&[&dir.join("report.7z")], EXTRACT);
    assert_eq!(PathBuf::from(&again.outputs[0]), dir.join("report_2.pdf"));
}

#[test]
fn archives_convert_between_formats() {
    let dir = temp_dir("convert");
    let folder = sample_folder(&dir);
    let zip = PathBuf::from(&drop_on(&[&folder], "zip").outputs[0]);
    // zip -> 7z -> tar.xz -> zip, the contents unchanged
    let seven = drop_on(&[&zip], "7z");
    assert!(seven.errors.is_empty(), "{:?}", seven.errors);
    let seven = PathBuf::from(&seven.outputs[0]);
    assert_eq!(file_name(&seven), "Project Files.7z");
    let xz = PathBuf::from(&drop_on(&[&seven], "tar-xz").outputs[0]);
    assert_eq!(file_name(&xz), "Project Files.tar.xz");
    fs::rename(&zip, dir.join("first.zip")).unwrap();
    let back = PathBuf::from(&drop_on(&[&xz], "zip").outputs[0]);
    assert_eq!(file_name(&back), "Project Files.zip");
    let out = PathBuf::from(&drop_on(&[&back], EXTRACT).outputs[0]);
    assert_same_tree(&out);

    // A ZIP dropped on ZIP is refused, not wrapped in another ZIP
    let paths = vec![back.to_string_lossy().into_owned()];
    let err = run(&paths, "zip", None, &quiet(), None).err().unwrap();
    assert!(err.contains("already a ZIP"), "{err}");
    // An Office file is a ZIP inside, but dropping it on ZIP packs it
    fs::copy(&back, dir.join("slides.pptx")).unwrap();
    let packed = drop_on(&[&dir.join("slides.pptx")], "zip");
    assert_eq!(file_name(Path::new(&packed.outputs[0])), "slides.zip");
}

/// A ZIP written by hand, with names as an attacker would choose them
fn hostile_zip(path: &Path, entries: &[(&str, &[u8])]) {
    let mut zip = zip::ZipWriter::new(File::create(path).unwrap());
    for (name, data) in entries {
        // `start_file` keeps the name as given, `..` and all
        zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn names_cannot_escape_the_folder() {
    let dir = temp_dir("zip-slip");
    let inside = dir.join("inside");
    fs::create_dir_all(&inside).unwrap();
    let archive = inside.join("evil.zip");
    hostile_zip(
        &archive,
        &[
            ("../escaped.txt", b"no"),
            ("ok/../../escaped2.txt", b"no"),
            ("/tmp/flipfile-absolute.txt", b"abs"),
            ("C:\\Windows\\win.txt", b"win"),
            ("safe/file.txt", b"yes"),
            ("__MACOSX/._file.txt", b"junk"),
        ],
    );
    let out = PathBuf::from(&drop_on(&[&archive], EXTRACT).outputs[0]);
    assert_eq!(out, inside.join("evil"));
    assert!(!dir.join("escaped.txt").exists() && !dir.join("escaped2.txt").exists());
    assert!(!Path::new("/tmp/flipfile-absolute.txt").exists());
    // Absolute names are kept, under the folder
    assert_eq!(fs::read(out.join("tmp/flipfile-absolute.txt")).unwrap(), b"abs");
    assert_eq!(fs::read(out.join("Windows/win.txt")).unwrap(), b"win");
    assert_eq!(fs::read(out.join("safe/file.txt")).unwrap(), b"yes");
    assert!(!out.join("__MACOSX").exists());
}

#[cfg(unix)]
#[test]
fn links_cannot_lead_outside() {
    let dir = temp_dir("links");
    let archive = dir.join("links.tar");
    let mut tar = tar::Builder::new(File::create(&archive).unwrap());
    let link = |tar: &mut tar::Builder<File>, name: &str, target: &str| {
        let mut h = tar::Header::new_gnu();
        h.set_entry_type(tar::EntryType::Symlink);
        h.set_size(0);
        tar.append_link(&mut h, name, target).unwrap();
    };
    let file = |tar: &mut tar::Builder<File>, name: &str, data: &[u8]| {
        let mut h = tar::Header::new_gnu();
        h.set_size(data.len() as u64);
        h.set_mode(0o644);
        tar.append_data(&mut h, name, data).unwrap();
    };
    link(&mut tar, "up", "../..");
    file(&mut tar, "up/pwned.txt", b"through the link");
    link(&mut tar, "abs", "/etc");
    link(&mut tar, "fine", "real/target.txt");
    file(&mut tar, "real/target.txt", b"target");
    tar.into_inner().unwrap();

    let out = PathBuf::from(&drop_on(&[&archive], EXTRACT).outputs[0]);
    // The file meant to go through the link was written as a plain file inside
    assert!(!dir.parent().unwrap().join("pwned.txt").exists());
    assert_eq!(fs::read(out.join("up/pwned.txt")).unwrap(), b"through the link");
    assert!(!out.join("abs").exists(), "link to /etc dropped");
    assert_eq!(fs::read_to_string(out.join("fine")).unwrap(), "target");
}

#[test]
fn a_bomb_stops_at_the_free_space() {
    let dir = temp_dir("bomb");
    let mut staging = Staging::create(dir.join("staging")).unwrap();
    staging.set_room(1 << 20);
    let mut zeros = std::io::repeat(0).take(10 << 20);
    let err = staging.file("bomb.bin", &mut zeros, None, None).unwrap_err();
    assert!(err.contains("free space"), "{err}");
    assert!(staging.check_size(2 << 20).is_err());
}

#[test]
fn password_protected_and_damaged_archives_fail_cleanly() {
    let dir = temp_dir("bad");
    let locked = dir.join("locked.zip");
    let mut zip = zip::ZipWriter::new(File::create(&locked).unwrap());
    let options = zip::write::SimpleFileOptions::default().with_aes_encryption(zip::AesMode::Aes256, "secret");
    zip.start_file("secret.txt", options).unwrap();
    zip.write_all(b"classified").unwrap();
    zip.finish().unwrap();
    let paths = vec![locked.to_string_lossy().into_owned()];
    let result = run(&paths, EXTRACT, None, &quiet(), None).unwrap();
    assert!(result.errors[0].contains("password-protected"), "{:?}", result.errors);

    // Cut in half
    let folder = sample_folder(&dir);
    for format in ["zip", "7z", "tar-gz", "tar-xz"] {
        let archive = PathBuf::from(&drop_on(&[&folder], format).outputs[0]);
        let bytes = fs::read(&archive).unwrap();
        fs::write(&archive, &bytes[..bytes.len() / 2]).unwrap();
        let paths = vec![archive.to_string_lossy().into_owned()];
        let result = run(&paths, EXTRACT, None, &quiet(), None).unwrap();
        assert_eq!(result.errors.len(), 1, "{format}");
        assert!(result.outputs.is_empty(), "{format}");
        fs::remove_file(&archive).unwrap();
    }
    // Not an archive at all
    let paths = vec![folder.join("readme.txt").to_string_lossy().into_owned()];
    let result = run(&paths, EXTRACT, None, &quiet(), None).unwrap();
    assert!(result.errors[0].contains("is not an archive"), "{:?}", result.errors);
    // No hidden folders left over
    let hidden: Vec<_> = fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().starts_with('.')).collect();
    assert!(hidden.is_empty(), "{hidden:?}");
}

#[test]
fn single_compressed_files_are_decompressed() {
    let dir = temp_dir("streams");
    let text = "line of a server log\n".repeat(10_000);
    let gz = dir.join("server.log.gz");
    let mut encoder = flate2::write::GzEncoder::new(File::create(&gz).unwrap(), flate2::Compression::default());
    encoder.write_all(text.as_bytes()).unwrap();
    encoder.finish().unwrap();
    let zst = dir.join("data.json.zst");
    fs::write(&zst, zstd::encode_all(text.as_bytes(), 3).unwrap()).unwrap();
    let xz = dir.join("notes.md.xz");
    let mut writer = lzma_rust2::XzWriter::new(File::create(&xz).unwrap(), lzma_rust2::XzOptions::with_preset(1)).unwrap();
    writer.write_all(text.as_bytes()).unwrap();
    writer.finish().unwrap();

    let out = drop_on(&[&gz, &zst, &xz], EXTRACT);
    assert!(out.errors.is_empty(), "{:?}", out.errors);
    assert_eq!(out.outputs, [dir.join("server.log"), dir.join("data.json"), dir.join("notes.md")].iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>());
    for p in &out.outputs {
        assert_eq!(fs::read_to_string(p).unwrap(), text);
    }
}

#[test]
fn archive_names() {
    assert_eq!(detect::stem(Path::new("/a/photos.tar.gz")), "photos");
    assert_eq!(detect::stem(Path::new("/a/Photos.TGZ")), "Photos");
    assert_eq!(detect::stem(Path::new("/a/notes.txt.gz")), "notes.txt");
    assert_eq!(detect::stem(Path::new("/a/v1.2.zip")), "v1.2");
    assert_eq!(staging::safe_path("a/./b//c"), Some(PathBuf::from("a/b/c")));
    assert_eq!(staging::safe_path("../x"), None);
    assert_eq!(staging::safe_path("/"), None);
    assert_eq!(staging::safe_path("C:/x"), Some(PathBuf::from("x")));
}

/// What flipfile writes opens in other tools: Info-ZIP's unzip and libarchive's bsdtar
/// (macOS' Archive Utility and Windows' built-in tar use libarchive)
#[cfg(target_os = "macos")]
#[test]
fn other_tools_read_what_flipfile_writes() {
    use std::process::Command;
    let dir = temp_dir("interop");
    let folder = sample_folder(&dir);
    let zip = PathBuf::from(&drop_on(&[&folder], "zip").outputs[0]);
    let test = Command::new("/usr/bin/unzip").arg("-t").arg(&zip).output().unwrap();
    assert!(test.status.success(), "{}", String::from_utf8_lossy(&test.stdout));
    for format in ["zip", "7z", "tar-gz", "tar-xz", "tar-bz2", "tar-zst"] {
        let archive = PathBuf::from(&drop_on(&[&folder], format).outputs[0]);
        let into = dir.join(format!("bsdtar-{format}"));
        fs::create_dir_all(&into).unwrap();
        let out = Command::new("/usr/bin/bsdtar").arg("-xf").arg(&archive).arg("-C").arg(&into).output().unwrap();
        if format == "tar-zst" && !out.status.success() {
            continue; // older libarchive builds lack zstd
        }
        assert!(out.status.success(), "{format}: {}", String::from_utf8_lossy(&out.stderr));
        assert_same_tree(&into.join("Project Files"));
        fs::remove_file(&archive).unwrap();
    }
}

/// Formats read through the system's archiver: an ISO and a CPIO made by bsdtar itself
#[cfg(target_os = "macos")]
#[test]
fn system_formats_extract() {
    use std::process::Command;
    let dir = temp_dir("system");
    let src = dir.join("disc");
    fs::create_dir_all(src.join("folder")).unwrap();
    fs::write(src.join("folder/a.txt"), "from the disc").unwrap();
    fs::write(src.join("b.txt"), "second").unwrap();
    for (ext, format) in [("iso", "iso9660"), ("cpio", "newc"), ("xar", "xar")] {
        let archive = dir.join(format!("disc.{ext}"));
        let made = Command::new("/usr/bin/bsdtar").args(["-c", "--format", format, "-f"]).arg(&archive).arg("-C").arg(&src).arg(".").output().unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        assert_eq!(sniff(&archive), Some(Kind::System), "{ext}");
        let out = drop_on(&[&archive], EXTRACT);
        assert!(out.errors.is_empty(), "{ext}: {:?}", out.errors);
        let out = PathBuf::from(&out.outputs[0]);
        assert_eq!(fs::read_to_string(out.join("folder/a.txt")).unwrap().trim_end_matches('\0'), "from the disc", "{ext}");
        assert_eq!(out.file_name().unwrap(), "disc_2", "{ext}"); // "disc" is the source folder
        fs::remove_dir_all(&out).unwrap();
        // ...and converted to ZIP
        let zip = drop_on(&[&archive], "zip");
        assert!(zip.errors.is_empty(), "{ext}: {:?}", zip.errors);
        fs::remove_file(&zip.outputs[0]).unwrap();
    }
}

/// Packing and extracting a large folder, timed (`cargo test --release archive_speed -- --ignored --nocapture`)
#[test]
#[ignore]
fn archive_speed() {
    let dir = temp_dir("speed");
    let root = dir.join("data");
    fs::create_dir_all(&root).unwrap();
    for i in 0..2000 {
        let text: String = (0..200).map(|j| format!("row {i} {j} value {}\n", (i * j) % 97)).collect();
        fs::write(root.join(format!("file{i}.csv")), text).unwrap();
    }
    for format in ["zip", "7z", "tar-gz", "tar-xz", "tar-zst"] {
        let start = std::time::Instant::now();
        let packed = drop_on(&[&root], format);
        let pack = start.elapsed();
        let start = std::time::Instant::now();
        let out = drop_on(&[Path::new(&packed.outputs[0])], EXTRACT);
        println!("{format}: {} -> {} bytes, pack {pack:?}, extract {:?}", packed.bytes_before, packed.bytes_after, start.elapsed());
        fs::remove_dir_all(&out.outputs[0]).unwrap();
        fs::remove_file(&packed.outputs[0]).unwrap();
    }
}


#[test]
fn names_sort_like_finder() {
    let mut names = vec!["file10.csv", "file2.csv", "File1.csv", "file1.csv", "a", "file02.csv"];
    names.sort_by(|a, b| write::natural_cmp(a, b));
    assert_eq!(names, vec!["a", "File1.csv", "file1.csv", "file2.csv", "file02.csv", "file10.csv"]);
}

#[cfg(unix)]
#[test]
fn a_dropped_link_packs_what_it_points_to() {
    let dir = temp_dir("dropped-link");
    fs::create_dir_all(dir.join("real")).unwrap();
    fs::write(dir.join("real/inside.txt"), "content").unwrap();
    std::os::unix::fs::symlink(dir.join("real"), dir.join("shortcut")).unwrap();
    let packed = drop_on(&[&dir.join("shortcut")], "zip");
    let out = PathBuf::from(&drop_on(&[Path::new(&packed.outputs[0])], EXTRACT).outputs[0]);
    assert_eq!(out, dir.join("shortcut_2"));
    assert_eq!(fs::read_to_string(out.join("inside.txt")).unwrap(), "content");
}

#[test]
fn very_long_names_still_extract() {
    let dir = temp_dir("long-name");
    let long = format!("{}.txt", "x".repeat(240));
    fs::write(dir.join(&long), "long").unwrap();
    let packed = drop_on(&[&dir.join(&long)], "zip");
    fs::remove_file(dir.join(&long)).unwrap();
    let out = drop_on(&[Path::new(&packed.outputs[0])], EXTRACT);
    assert!(out.errors.is_empty(), "{:?}", out.errors);
    assert_eq!(fs::read_to_string(dir.join(&long)).unwrap(), "long");
}

fn with_password(paths: &[&Path], format: &str, password: Option<&str>) -> Result<BatchResult, String> {
    let paths: Vec<String> = paths.iter().map(|p| p.to_string_lossy().into_owned()).collect();
    run(&paths, format, None, &quiet(), password)
}

#[test]
fn locked_archives_need_their_password() {
    let dir = temp_dir("locked");
    let folder = sample_folder(&dir);
    for format in ["zip-lock", "7z-lock"] {
        assert!(with_password(&[&folder], format, None).err().unwrap().contains("password is needed"));
        assert!(with_password(&[&folder], format, Some("abc")).err().unwrap().contains("at least 4"));
        let packed = with_password(&[&folder], format, Some("kopi susu 2026")).unwrap();
        let archive = PathBuf::from(&packed.outputs[0]);
        let bytes = fs::read(&archive).unwrap();
        if format == "7z-lock" {
            // 7Z hides the names too
            assert!(!bytes.windows(9).any(|w| w == b"readme.tx"), "names are encrypted");
        }
        // Nothing readable inside without the password
        assert!(!bytes.windows(13).any(|w| w == b"hello archive"), "{format}: contents are encrypted");

        let locked = with_password(&[&archive], EXTRACT, None).unwrap();
        assert!(locked.errors[0].contains(LOCKED), "{format}: {:?}", locked.errors);
        let wrong = with_password(&[&archive], EXTRACT, Some("teh manis")).unwrap();
        assert!(wrong.errors[0].contains("wrong password"), "{format}: {:?}", wrong.errors);
        let opened = with_password(&[&archive], EXTRACT, Some("kopi susu 2026")).unwrap();
        assert!(opened.errors.is_empty(), "{format}: {:?}", opened.errors);
        let out = PathBuf::from(&opened.outputs[0]);
        assert_same_tree(&out);
        fs::remove_dir_all(&out).unwrap();
        fs::remove_file(&archive).unwrap();
    }
    // An archive dropped on a locked format gets a locked copy
    let zip = PathBuf::from(&drop_on(&[&folder], "zip").outputs[0]);
    let locked = with_password(&[&zip], "zip-lock", Some("rahasia!")).unwrap();
    assert_eq!(file_name(Path::new(&locked.outputs[0])), "Project Files_locked.zip");
    assert!(with_password(&[Path::new(&locked.outputs[0])], EXTRACT, None).unwrap().errors[0].contains(LOCKED));
}

#[test]
fn comic_books_pack_and_convert() {
    let dir = temp_dir("comics");
    let pages = dir.join("Chapter 1");
    fs::create_dir_all(&pages).unwrap();
    for i in 1..=3 {
        fs::write(pages.join(format!("page-{i:02}.jpg")), vec![i as u8; 1000]).unwrap();
    }
    // A folder of pages becomes a comic book
    let made = drop_on(&[&pages], "cbz");
    assert_eq!(made.errors, Vec::<String>::new());
    let cbz = PathBuf::from(&made.outputs[0]);
    assert_eq!(cbz, dir.join("Chapter 1.cbz"));
    assert_eq!(sniff(&cbz), Some(Kind::Zip));
    // A comic book is an archive: on ZIP it converts instead of going inside a ZIP, and
    // a .cbz on CBZ is already one
    let zipped = drop_on(&[&cbz], "zip");
    let zip = PathBuf::from(&zipped.outputs[0]);
    assert_eq!(zip, dir.join("Chapter 1.zip"));
    let back = drop_on(&[&zip], "cbz");
    assert!(back.outputs[0].ends_with("Chapter 1_2.cbz"), "{:?}", back.outputs);
    let again = run(&[cbz.to_string_lossy().into_owned()], "cbz", None, &quiet(), None);
    assert!(again.err().unwrap().contains("already a CBZ"));
    let out = drop_on(&[&cbz], EXTRACT);
    assert_eq!(fs::read(PathBuf::from(&out.outputs[0]).join("page-02.jpg")).unwrap(), vec![2u8; 1000]);
}
