# Changelog

All notable changes to flipfile are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.21.0] - 2027-01-02

### Changed

- Rooms open after a short hold. Pointing at a slice that leads to another ring (Photo,
  Tools, Upscale, Back and so on) fills a ring around the circle for half a second before
  it opens, so passing over one no longer switches the ring. After a paste, a click opens
  it right away. How long the hold is, from 0.2 to 1.5 seconds, is set in Ring Workshop →
  Look.
- The Ring Workshop is laid out in tabs instead of one long page: **Ring** (the ring's
  slices and the formats to add), **Profiles**, **Look** (theme, size, speed, glass) and
  **Translate**. Rooms are picked by icon with their inner rings below, including Compress,
  Upscale and Transform. The catalog opens on the formats that suit the ring, shows a few of
  each kind under All with the rest one click away, and its search looks through everything.

### Fixed

- Dragging the **Ring size** slider follows the pointer. The panel moves as the circle
  grows, which pulled the slider from under the pointer and could throw the size back and
  forth between its smallest and largest.

## [0.20.0] - 2026-12-25

### Added

- **Translate** (Office, PDF): a PDF into another language with its layout kept. Text is
  written where it stood, in the same style, and forms, tables, columns, links and
  formulas stay in place. 24 languages. It needs a translation model, which is an optional
  download in the Ring Workshop: Fast (1.3 GB) or Accurate (5.1 GB). After that it works
  offline like everything else, and the model can be removed again there. Codes, commands
  and web addresses are left as they are. Not available on Intel Macs. Scans need PDF,
  Searchable first, text inside pictures stays as it is, and right-to-left languages
  aren't supported yet.

## [0.19.0] - 2026-12-24

### Added

- **Christmas theme** (Ring Workshop → Ring Look, macOS): a Santa hat on the circle, a
  snowy scene in its middle, snow on the slices, and lights, a forest and falling snow in
  the Workshop. It turns on by itself the first time you open this version, if that is
  before January 7. Pick another theme in Ring Look and that one stays. With Reduce
  Motion on, nothing moves.

## [0.18.0] - 2026-12-21

### Added

- **Ring size** in the Ring Workshop (Ring Look): the circle and its labels from 80 to
  200%, changing as the slider moves. Panels beside the circle keep their own size.
- **17 more themes** (macOS): Slate, Champagne, Mocha, Navy, Indigo, Plum, Orchid,
  Sakura, Burgundy, Crimson, Copper, Amber, Gold, Olive, Lime, Emerald and Teal, 23 in
  all plus your own colours.
- **Behind the circle** (macOS): the circle blurs what is behind it, so a page full of
  text never runs through its labels. Choose Clear in Ring Look for the old clear glass.
- **MP4 and MOV keep their video** when ffmpeg is installed: H.264 and HEVC are copied
  instead of encoded again, which takes a fraction of a second. Other videos use the
  Mac's hardware encoder. Fixes #92, reported by
  [@mauriciomendoza93-eng](https://github.com/mauriciomendoza93-eng).
- A converting video shows how far along it is, and **Esc** on a busy circle stops the
  batch. Quitting flipfile stops every tool it started.

### Changed

- The middle of the circle takes the theme too, with the same frost as the slices and a
  shade under its text, so it reads over a white page. It has a polished finish now, and
  "Slice frost" is called "Frost".
- The update window shows the version you have and the new one, and what is new as a
  readable list. Downloads show their progress in MB.
- Closing the ring: the slices fall back into the circle smoothly.
- Ring Look is grouped into Size, Theme and Glass, with the themes in an even grid.
- The install scripts check every download against the release's SHA256SUMS.txt and
  stop if it does not match. The macOS script no longer clears file attributes, and the
  Homebrew cask now says why it removes the quarantine flag.
- npm dependencies are pinned to exact versions.

### Fixed

- A video that is stopped or fails no longer leaves a half-written file behind.

## [0.17.0] - 2026-12-16

### Added

- **SVG drawings** as input on every system: drawn sharp with their text, small icons
  at 1024 px, on to PNG, JPG, PDF and every other format and photo tool. Pictures an
  SVG links to on disk are left out; only files you drop are read.
- **More image inputs**: macOS icons (.icns), Netpbm PBM, PGM, PNM and PAM, DDS game
  textures (DXT1/3/5) and Farbfeld.
- **Subtitle files**: TTML and DFXP, SAMI (.smi), MicroDVD and SubViewer (.sub) are
  read; **TTML** is written, from subtitle files and from Transcribe (pick it in the
  Ring Workshop).
- **Fonts**: **EOT** (Files → Fonts) to and from TTF, WOFF and WOFF2; a font
  collection (.ttc, .otc) gives each of its fonts in a folder, named after the font.
- **TOML** and **JSON Lines** (Office → Data), read and written; INI and .properties
  settings files are read as section, key and value rows.
- **FictionBook** (.fb2) e-books and XHTML pages are read, on to EPUB, Word, PDF and
  the other document formats.
- **CBZ** (Files → More): a folder of pages becomes a comic book, and a .cbr, .cb7 or
  .cbt becomes a .cbz.

### Changed

- JSON and TOML to CSV, Excel and the other tables keep the columns in the file's
  order, instead of sorting them alphabetically.

### Fixed

- Data exports (CSV, JSON, YAML, TOML, SQL, XML, a new workbook) keep numbers as
  numbers whatever the computer's region: 9.50 no longer becomes the text "9,5", and a
  cell in a Rupiah or other accounting format gives its amount instead of only "Rp".
  Tables that go into a PDF, Word or slides still show numbers as Excel does.

## [0.16.0] - 2026-12-14

### Added

- **Liquid glass on macOS**: the circle's glass is now clear, so the desktop bends
  through it instead of being frosted over. The slices keep a light frost, with a soft
  shade where their labels sit so they stay readable over a bright window. The Ring
  Workshop has real glass behind it too.
- **Ring Look** in the Ring Workshop (macOS): colour themes for the glass (Midnight,
  Ocean, Violet, Rose, Sunset, Forest, or your own two colours), how frosted the slices
  are, and how dark the Workshop's card is. Every theme keeps white text readable.
- **Show in Dock** in the menu bar menu (macOS): untick it and flipfile lives in the menu
  bar only, out of the Dock and Cmd+Tab. The menu bar icon, the shortcut and the circle
  keep working. Requested by @beckermattan in #80.
- **Searchable** (Office → PDF): scanned PDFs and photos of documents become PDFs whose
  text can be searched, selected and copied, looking exactly as before. Pages that
  already have text are left alone. macOS and Windows (their own text recognition).
- **Numbers** (Office → PDF): every page numbered at its bottom centre.
- **Watermark** (Office → PDF): your words across every page, light and see-through;
  the round card asks for them, "CONFIDENTIAL" to start with.
- **Pages** (Office → PDF): a PDF's pages in a card beside the circle, to drag into
  another order, turn, or leave out; saved as a new PDF next to the original, each page
  kept as it is. A PDF dropped on the Photo Editor opens here too.

### Fixed

- **Merge PDFs**: fillable forms stay fillable (their fields are put back into the
  document's form, same-named fields numbered so they fill apart), and bookmarks are
  kept: each merged file gets a bookmark holding its own. Reported by @ssaammuueell1.

## [0.15.1] - 2026-12-11

### Added

- **Keep on Top** in the menu bar or tray menu: the circle, and the summary panel beside it,
  stay above other windows, so the circle is still in view after clicking into Finder or
  Explorer to pick up a file. On by default; untick it for an ordinary window.
  Contributed by @ssaammuueell1.

### Fixed

- **Windows and Linux**: the circle and its rings are nearly solid there, so their labels
  stay readable over a busy wallpaper (a Mac keeps the native glass). Contributed by
  @ssaammuueell1.

## [0.15.0] - 2026-12-11

### Added

- **Files room** in the lobby, for archives. Drop files or folders on **ZIP**, **7Z** or
  **TAR.GZ** (and TAR, TAR.XZ, TAR.ZST, TAR.BZ2 under More) and they go into one archive
  next to them, with their folders, times, permissions and links. ZIP compresses on every
  core and stores already compressed files (photos, videos) as they are; 7Z and TAR.XZ use
  LZMA2 on every core.
- **Extract** opens ZIP, 7Z, TAR and its compressed forms, and single `.gz`, `.xz`, `.zst`,
  `.bz2` and `.lz` files. RAR, ISO, CAB, XAR, CPIO and DEB are opened with the archiver the
  system already has. An archive holding one file or folder gives back that file or folder.
  Nothing is written outside the destination, links pointing outside it are dropped, an
  archive that would fill the disk is stopped, and a failed extraction leaves nothing behind.
- **Password-protected archives**: ZIP · password and 7Z · password lock what is dropped
  with AES-256 (7Z hides the file names too). The password is typed twice on a round card
  that shows how strong it is, and is never kept.
  Extract asks for the password of a locked ZIP or 7Z, and again when it was wrong.
- **Archive conversion**: an archive dropped on another archive format is converted with the
  same contents (`photos.rar` → `photos.zip`).
- **Subtitle conversion**: an SRT, VTT, ASS/SSA, LRC or SBV file dropped on Transcribe or
  Video → Tools → Subtitles is converted to the format picked instead of being transcribed.
  Line breaks and italics are kept; UTF-16 and old Windows encodings are read.
- **Transcribe** writes **LRC** synced lyrics and styled **ASS** subtitles too.
- **PDF Tools** (Office → PDF): Split every page into its own PDF, Rotate all pages, pull
  out the Images inside (JPEG photos byte for byte, repeated logos once), and Unlock a PDF
  that opens without a password but forbids printing or copying.
- **JPEG XL**: `.jxl` photos open on every system and convert to any format; Photo →
  Formats → Pro / 3D → **JXL** writes lossless JPEG XL.
- **Animations stay animated**: an animated GIF, WebP or PNG converted to GIF, WEBP or PNG
  keeps every frame and its timing (before, only the first frame was kept). PNG output is
  APNG.
- **Fonts** (Files → Fonts): TTF/OTF to WOFF2 or WOFF for websites, and back. WOFF2 uses
  the glyf transform, so fonts come out about a third of their size; every table is kept.

## [0.14.1] - 2026-12-10

### Added

- **Windows**: a Microsoft Store package (MSIX). When flipfile is installed from the Store,
  the Store keeps it up to date, so "Check for Updates" is hidden in that version. The
  installers on GitHub keep their own updater as before.

### Changed

- Dependency updates: tauri 2.12.5, vite 8.4.2 and other patch releases.

## [0.14.0] - 2026-12-08

### Added

- **Merge PDFs**: drop several PDFs on **PDF** and they become one, `firstfile_merged.pdf`,
  in the order they were dropped. PDFs and photos can be mixed: each photo becomes a page
  the size of the documents around it (a landscape photo on landscape paper). Pages are
  copied as they are, so their text stays selectable and searchable. A PDF that can't be
  added (password-protected or damaged) is reported, and the others are merged without it.
  The circle says what came of it: "3 files → 1 PDF · 12 pages".

### Fixed

- **Windows and Linux**: tooltips named Mac keys. The badge under the circle said
  "Open Ring Workshop (Cmd+,)"; it now says Ctrl+, there (and ⌘, on a Mac). The Photo
  Editor's Undo and Redo now show Ctrl+Z and Ctrl+Y instead of "Cmd/Ctrl+Z".
- **Windows**: an image whose header claims an absurd size (a "decompression bomb", such as
  100 000 × 100 000 pixels) closed flipfile: when the built-in decoders refused it, the
  Windows decoder tried to set aside 40 GB for its pixels. Images over 250 megapixels are
  now refused before anything is allocated, and running out of memory is reported as an
  error instead of ending the app (on macOS too).

## [0.13.0] - 2026-11-25

### Added

- **Upscale is now three tools** (*Photo → Tools → Upscale ›*), each 2× or 4×:
  - **Photo**: a photo made larger and better, in its own colours: dull colours get a
    little more life and the picture a touch more clarity, never a different hue. A new
    detailed upscaler (Real-ESRGAN x4plus blended with 4xNomos8kSC, x4plus trained further
    on real photos) keeps x4plus's crispness, with leaves, fabric and skin that still look
    like a photo when zoomed in instead of blocky, paper-like surfaces. Faces are
    restored as before.
  - **Text**: documents, screenshots, chats and posters. The writing is read by the
    system's OCR and every word read with certainty is typed again, crisp, in the closest
    font, size, weight and ink colour, on the picture's own background. JPEG speckle is
    cleaned first (FBCNN). Doubtful words, styled lettering and very small text keep their
    own pixels, sharpened: no word is ever invented. Retyping works on macOS and Windows;
    Linux enlarges writing faithfully.
  - **Plain**: larger only, with texture and faces, the colours untouched.
- **Colorize** (*Photo → Tools*): a black-and-white or sepia photo coloured by DDColor,
  keeping its own light, shade and detail, same size and format (`photo_colorized.jpg`).
  A photo already in colour is left alone.
- Upscaling a picture that is mostly text as a photo now suggests Upscale › Text.

### Changed

- Blurry photos are no longer halved first and enlarged the rest of the way by Lanczos,
  which looked blocky when zoomed in: they are sharpened at their own size.
- AI Upscale used to redraw small text as other words ("Catatan kecil" came back as
  "Cafatan kook"); Upscale Text fixes that, and Upscale Photo no longer holds back for text.
- The installers are about 300 MB larger: the new models (from the `models-3` and `models-4` releases),
  the open fonts Upscale Text types in, and its word list.

## [0.12.1] - 2026-11-20

### Fixed

- **macOS**: every conversion that reads a PDF (PDF → Word, Excel, images, …) failed with
  "The PDF engine is missing. Please reinstall flipfile.", and reinstalling did not help.
  The app's hardened runtime refused to load the bundled PDF engine; it is now allowed to.
- When the PDF engine is present but cannot be loaded, the message now says so (with the
  reason) instead of asking for a reinstall. On Windows, a missing engine now points to
  antivirus software, and to choosing Retry rather than Ignore in the installer.

## [0.12.0] - 2026-11-20

### Added

- **Photo Editor**: drop a photo on the new **Edit** slice (Photo ring; also in the Ring
  Workshop's catalog under Photo Tools) and it opens in a glass card beside the circle.
  - **Adjust**: brightness, contrast, saturation and warmth, on tracks coloured by what
    they do; double-click a slider to reset it.
  - **Looks**: Vivid, Bright, Warm, Cool, Dramatic, Fade, Mono and Noir, each previewed on
    the photo itself; a look sets the sliders, which can fine-tune it.
  - **Crop & Rotate**: drag the corners and edges or lock a shape (Square, 4:5, 3:4, 2:3,
    9:16, 4:3, 3:2, 16:9, the photo's own); turns and flips carry the crop with them.
  - **Resize**: an exact width or height, 75/50/25 %, or the longest side (3840 to
    1080 px), never enlarged; the photo shrinks on screen inside the outline of its old
    size and is drawn no sharper than it will be saved.
  - Undo and redo (Cmd/Ctrl+Z, Shift+Cmd/Ctrl+Z), hold `\` or **Hold to compare** to see
    the photo before its adjustments, a glow of the photo's own colours behind it.
  - **Cancel** asks before throwing edits away; **Save** writes `name_edited.ext` next to
    the original (Downloads for a pasted image) at full resolution and in its own format,
    and the circle says **Saved** (click it to show the file). Camera RAW, PSD and
    JPEG 2000 are saved as JPG (PNG with transparency). Cmd/Ctrl+S saves and keeps editing.
  - **S · M · L** and the corner grip size the editor; the size chosen is remembered.
  - The photo is opened with the converter's own decoder (HEIC, RAW, colour profiles) and
    edited as a preview of at most 2048 px; saving applies the same edits, in the same
    order and with the same arithmetic, to the full-resolution photo.

### Changed

- **Panels slide in and out smoothly**: the Ring Workshop and the Photo Editor slide out
  from the circle once the window has grown, and back before it shrinks.
- **The circle no longer jumps** when a panel opens or closes, or while it is resized: it
  stays at the same spot in every mode, and the window grows from its top-left corner.
- ONNX Runtime (the AI Upscale engine on Windows and Linux) is now downloaded from
  Microsoft's NuGet packages: its GitHub repository went away. The Linux libraries are
  byte for byte the same as before.

### Fixed

- Text could be selected and dragged out of the window like a copy (on macOS and Linux).

## [0.11.0] - 2026-11-16

### Added

- **Compress levels for documents**: Word, Excel and PowerPoint files (DOCX, XLSX, PPTX and
  their macro and template variants, XLSB), OpenDocument (ODT, ODS, ODP, ODG) and EPUB books
  can now be compressed at Light · Balanced · Strong · Extreme, with the live estimate. The
  file keeps its format, text, styles, formulas, charts, macros and layout.
  - Each picture is scaled to 200/150/110/72 dpi at the largest size it is shown in the
    document (DrawingML extents, crops and VML shapes in Office; frame sizes in
    OpenDocument), as Word's own "Compress Pictures" does; pictures whose size isn't known
    fit a 13.33 in widescreen slide, a book's pictures 2400/1800/1400/1000 px.
  - Photos stored as PNG, BMP or TIFF become JPEG from Balanced on (screenshots, drawings
    and transparent pictures stay PNG; BMP and TIFF always become PNG). The part is renamed
    and its relationships, manifest entries and content types follow; a picture whose
    references can't all be found safely keeps its format.
  - Videos (MP4, M4V, MOV) and recordings in presentations get the level's bitrate through
    the same engines as a lone video; their saving is estimated from their length.
  - Every part is deflated at the highest level; `mimetype` stays first and stored in
    OpenDocument and EPUB. Signed documents are refused rather than broken, and old
    `.doc`/`.xls`/`.ppt` files say to save them in the new format first.
  - Measured on real files: a 7.2 MB report became 3.0 MB at Balanced and 1.0 MB at
    Extreme; an 8.2 MB slide deck 4.4 MB and 3.3 MB, rendering the same.
- **Animated GIFs stay animated when compressed** (before, they kept only their first
  frame): frames are stored as only what changed since the one before, with each frame's
  own palette or one shared by the whole animation, whichever is smaller. Light keeps the
  colours exact; Balanced lets go of changes too small to see; Strong scales to 480 px and
  Extreme to 320 px with every other frame dropped (the animation lasts as long).
- **Camera RAW, Photoshop and JPEG 2000 files can be compressed** (macOS and Windows): DNG,
  CR2, CR3, NEF, ARW, RAF, ORF, RW2 and other RAW formats, PSD/PSB and JP2 become JPG (WebP
  when transparent) at every level.

## [0.10.0] - 2026-11-16

### Added

- **Excel → PDF: charts, shapes and text boxes**: column and bar (clustered, stacked, 100%),
  line, area, pie and doughnut, and scatter charts are drawn with their title, legend, axes,
  gridlines and data labels, in the series' or the theme's colours. Charts without a cached
  copy of their numbers read them from the cells. Shapes, text boxes, arrows, connectors and
  groups keep their outline, fill and text, in the order they are stacked.
- **Excel → PDF: Format as Table and conditional formatting**: table styles (all 60 built-in
  ones, from the workbook's theme, and custom ones) give header colours, banded rows and the
  totals row. Conditional formats are evaluated: highlight rules (values, formulas, text,
  top/bottom, above average, duplicates, dates), colour scales, data bars and icon sets.
- **Excel → PDF: formulas without a stored result are worked out**: workbooks exported by
  web apps and libraries often keep only the formula; the common functions (sums, counts,
  IF/IFS, lookups, text, dates, rounding, SUMPRODUCT, SUBTOTAL) are computed instead of
  printing an empty cell.
- **Excel → PDF: rich text, rotated and stacked text, gradient fills, diagonal borders**.
- **PDF → Excel rebuilt**: tables come back as real cells instead of one line of text per
  row. Tables drawn with lines keep merges, borders, shading and row heights; tables without
  lines (bank statements, invoices) are found from columns that line up, with wrapped text
  kept in its cell. A table running over pages becomes one, its repeated heading dropped.
  Amounts (Rp, $, …), percentages, dates (Indonesian month names too) and times become
  numbers in the notation the document uses; codes, account, ID and phone numbers stay text.
  Titles keep their size and weight, shading becomes the cells' fill, and scanned PDFs are
  read with the system's text recognition. CSV and the other data formats from a PDF use the
  same tables.

### Changed

- **Excel → PDF: sheets without a print setup are laid out to be read**: wide tables turn to
  landscape and shrink so every column fits across the page (instead of a few columns per
  page), and a table's heading row repeats on every page. Sheets with their own print setup
  keep Excel's layout.

### Fixed

- **Excel → PDF: numbers no longer turn into #### and text no longer gets cut** where Excel
  shows it whole: text is now measured the way Excel measures it (whole pixels per
  character).

## [0.9.1] - 2026-11-15

### Added

- **Compress levels show their size on any ring**: levels added to a ring in the Ring
  Workshop now show the size they will give, on their slice and in the centre, as in the
  Option/Alt ring. On Linux, which has no Option/Alt ring, that is how to get them.

## [0.9.0] - 2026-11-14

### Added

- **Compress levels with a live size estimate (Option/Alt ring)**: holding ⌥ Option (Alt on
  Windows) while dragging now shows **Light · Balanced · Strong · Extreme** for photos, PDFs,
  videos and recordings, beside the size presets (50% · 1080p · 720p · Original). Pointing at
  a level shows what it will make of the files before the drop (`4.2 MB → 610 KB`,
  `−85% · Fine detail softens · max 1920 px`), and every level's slice shows its estimated
  size.
  - Photos: JPG/WebP/AVIF/HEIC keep their format at the level's quality (82/72/58/40) and
    longest side (3200/1920/1280 px from Balanced); PNG/TIFF stay lossless at Light and
    become JPG, or WebP when transparent, from Balanced on.
  - PDFs (lopdf, MIT): the pictures inside are scaled to 200/150/110/72 dpi of the largest
    page and re-encoded as JPEG, every stream is compressed and objects are packed into
    object streams; text, fonts, vectors and layout are untouched. Masks, CMYK, JPEG 2000,
    JBIG2 and fax pictures are kept. The result must open in PDFium with the same pages.
  - Videos (MP4, H.264 + AAC): a bitrate under both the level's ceiling and a share of the
    video's own, the shorter side capped at 1080/1080/720/480. ffmpeg when installed, else
    AVFoundation on macOS (hardware encoder; a 47 s 1080p video in 2–8 s, estimates within
    5%) and Media Foundation on Windows. Portrait videos stay portrait.
  - Recordings (M4A AAC, or MP3 with ffmpeg): 160/128/96/48 kbps, mono at Extreme.
  - Never larger than the original: a file that can't get smaller is copied and marked
    "Already compact".
  - Files being dragged over the window may now be read to measure them (never converted or
    written next to before they are dropped).
- **Notification bubbles beside the circle**: a bubble up and to the right of the circle (the
  other way round at a screen's edge, following the circle when it moves) says what failed
  and why, file by file, and what a compression gained and cost: `4.4 MB → 610 KB −86%`,
  **Gains** (3.8 MB saved, fits 1 MB upload limits) and **Costs** (now a JPG, fine detail
  softens, max 1920 px), with **Show in Finder/Explorer**. It never takes the focus, sizes
  its window to itself, stays while the pointer rests on it and goes after 7 s (9 s for
  failures).

### Fixed

- **The Option/Alt ring's Compress failed for anything but photos**: it only lowered the
  encoder quality in the file's own format, so PDFs and videos failed with an error and PNGs
  didn't get smaller. It is replaced by the compress levels above. The 4K preset left the
  ring (it stays in the tray menu).
- **Transcribe's timestamps were seconds off, and far apart**: a Word or Markdown transcript of
  a 47 s video had three timestamps, each in the middle of a sentence, and subtitles started
  seconds early after a pause. Now:
  - Every word is placed where it is heard (whisper.cpp's dynamic time warping), within a
    third of a second of the sound; Whisper's own timestamps put words up to five seconds
    early after a pause. It takes about a fifth longer on a CPU and half as long again on
    Apple silicon's GPU (226 s of speech in 17 s instead of 11 s on an M1 Pro).
  - Silence, music and noise are cut out first (Silero VAD, MIT, ~1 MB, bundled): Whisper no
    longer writes "Thank you for watching." over a quiet room or repeats a sentence over a
    song, and a recording with nobody speaking says so.
  - Whisper is nudged to punctuate: voice-overs over music came out as one lowercase run
    without a full stop, cut mid-sentence. They now come out in sentences, and every subtitle
    and paragraph begins with one.
  - A paragraph spans at most 12 s instead of 20 s (two or three sentences, each with its
    timestamp), and timestamps round down, so seeking to one starts just before its words.

## [0.8.1] - 2026-11-13

### Fixed

- **Transcribe: transcripts without punctuation came out as one paragraph at 0:00**: when
  Whisper writes no punctuation at all (voice-overs over music often come out that way), a
  whole recording became one sentence, so the Word, Markdown and TXT transcripts had a single
  paragraph stamped 0:00. Sentences without a full stop now also end where one of Whisper's
  phrases ends (once 6 s long), paragraphs span at most 20 s, and subtitles prefer to cut at
  the end of a phrase.

### Changed

- **AI Upscale: a higher size limit**: the result (the photo's pixels × 2² or 4²) could be at
  most 64 MP, which refused Upscale 2× on an ordinary 20 MP camera or phone photo. Raised to
  200 MP: a 50 MP photo now fits at 2×, a 12.5 MP one at 4×. The memory a picture needs scales
  with it, not any fixed amount, so this isn't a tradeoff against lower-end computers.

## [0.8.0] - 2026-11-12

### Added

- **Transcribe: recordings and videos to subtitles and transcripts (macOS, Windows, Linux)**:
  drop a recording or a video on **Music → Transcribe** or **Video → Tools → Subtitles** and
  pick **SRT**, **VTT**, **TXT**, **Word** or **MD**. Whisper `small` (OpenAI, MIT) writes
  down what is said in the language it hears (99 languages, Indonesian included), on the
  computer.
  - Engine: whisper.cpp (MIT) through `whisper-rs`; on Apple silicon on the GPU through
    Metal with a beam search of 5 (109 s of speech in 6.5 s on an M1 Pro), elsewhere on the
    CPU with greedy decoding (19 s on the same Mac's CPU). x86-64 builds need AVX2, checked
    before the engine runs. Flash attention is used on the GPU only (it made the CPU 1.7×
    slower); ggml's Metal residency sets are off, so quitting during a transcription
    can't abort the app.
  - Audio is read without ffmpeg: Symphonia (MPL-2.0) for WAV, AIFF, CAF, FLAC, MP3, Vorbis,
    AAC and ALAC in their files and in MP4/MOV/MKV/WebM, opus1 (BSD-3-Clause) for Opus
    (WhatsApp voice notes); then downmixed and resampled to 16 kHz by a windowed-sinc
    polyphase filter. Other formats go through ffmpeg when installed, else afconvert and
    avconvert (macOS) or Media Foundation (Windows).
  - Subtitles: a cue per sentence, long sentences cut after a comma or evenly (at most two
    lines of 42 characters and 7 s), named after the video (`clip.srt`). Transcripts: in
    paragraphs at the speaker's pauses, with timestamps in Word and Markdown.
  - AI Summary (macOS) reads recordings and videos too: transcribed first ("Listening ·
    37%"), then summarised.
  - The model (`ggml-small-q5_1.bin`, 190 MB) is fetched by `npm run fetch-models` from the
    whisper.cpp project on Hugging Face, pinned by SHA-256, and bundled on every system.

## [0.7.1] - 2026-11-10

### Changed

- **AI Upscale: faces in HD**: faces are now drawn by 4xFaceUpSharpLDAT (CC-BY-4.0, Philip
  Hofmann), a 4x upscaler trained on faces: sharp eyes, lashes, brows, hair and skin. A face
  large enough to read (a selfie, a portrait) is drawn straight from the photo, so glasses,
  jewellery and the person's features stay exactly as they are; before, every face was redrawn
  by RestoreFormer++ at 512 px and enlarged by bicubic, which made selfies upscaled 4x soft and
  could change glasses. Small or damaged faces are still restored by RestoreFormer++ first, then
  enlarged by the face upscaler to the size they are drawn at.
  - Runs on the GPU (Core ML on the Mac, ONNX Runtime with DirectML on Windows): about 30 s for a
    selfie's face on an M1 Pro. Where it would take more than 45 s a face (2 min a picture),
    faces are only restored, as before.
  - The network (DAT) was reimplemented for flipfile in `scripts/upscale-model/dat.py`; the
    models (release `models-2`) grow by about 32 MB.

## [0.7.0] - 2026-11-08

### Added

- **AI Upscale 2× / 4× with face restoration (macOS, Windows, Linux)**: drop a small, blurry or old photo on
  **Upscale 2×** or **Upscale 4×** in *Photo → Tools* and flipfile redraws it two or four times
  larger, restoring every face in it.
  - Faces are found (macOS Vision; YuNet, MIT, on Windows and Linux), aligned to a 512 px template and redrawn by RestoreFormer++
    (Apache-2.0; model code written for flipfile), which keeps each person's identity, then blended
    back over an ellipse; faces that touch are handed over smoothly, without seams.
  - The rest of the picture is upscaled by Real-ESRGAN (BSD-3-Clause): x4plus for pictures up to
    Full HD when the computer is quick enough, the fast compact model otherwise, tile by tile with
    overlapping margins so no seams show; 2× is the 4× result averaged down. How quick the
    computer is gets measured as it works: when x4plus turns out far too slow, the picture starts
    over with the compact model after a few tiles, and later pictures go to it straight away.
  - Large but blurry pictures (old photos shown bigger than they were taken, screenshots of them)
    are recognised and halved first, so they come back sharper rather than only bigger.
  - All on the computer, with the progress shown in the circle. macOS: Core ML (Neural Engine and
    CPU), a few seconds for a small photo, about 15 for Full HD to 4K on an M1 Pro. Windows: ONNX
    Runtime on the GPU through DirectML (any DirectX 12 GPU), the CPU without one. Linux: ONNX
    Runtime on the CPU. The file keeps its format and transparency (`photo_2x.jpg`); results up
    to 64 MP.
  - The models (about 110 MB) are bundled; builds download them with `npm run fetch-models`, and
    ONNX Runtime 1.24.4 (Microsoft's official build; telemetry off) with
    `npm run fetch-onnxruntime`, all pinned by SHA-256.
- **Mute video without ffmpeg (macOS, Windows)**: *Video → Tools → Mute* now works out of the box.
  macOS removes the audio through AVFoundation without re-encoding the video (lossless, portrait
  videos stay portrait) and keeps a MOV a MOV (`clip_muted.mov`); Windows re-encodes through its
  built-in Media Foundation engine, to MP4.

## [0.6.1] - 2026-11-07

### Fixed

- **Video on Windows**: MOV → MP4 (and 1080p, 720p and Compress) no longer fails with
  "requires ffmpeg". Without ffmpeg, Windows' built-in Media Foundation engine converts the
  video, keeping portrait videos portrait and the original frame rate. iPhone (HEVC) videos
  need Windows' HEVC Video Extensions.
- **Check for updates** no longer says "Could not check for updates": releases now include
  the signed update files (`latest.json`) the in-app updater looks for.

## [0.6.0] - 2026-11-06

### Added

- **AI Summary (macOS, Apple Intelligence)**: drop a document on **AI ✦** in the lobby and a
  glass panel beside the circle explains it, written live by Apple's on-device model: document
  type, headline, the one thing to know, key points, key figures, to-dos and topics.
  - Reads PDF, Word, PowerPoint, Excel, Markdown, web pages, e-books, and scans or photos of text
    (text recognition first); legacy `.doc`/`.ppt`/`.xls` through Word, PowerPoint, Excel or LibreOffice.
  - Long documents are read part by part with live notes; very long ones are condensed to their
    most telling sentences first, so a book takes about a minute.
  - **Ask**: questions about the document (typed, or one of three it suggests) are answered from
    its most relevant passages, or with "the document doesn't say".
  - Written in the document's language; one click translates the summary into the Mac's language
    and back.
  - Copy as Markdown (`⌘C`), save as `name_summary.md` next to the original (`⌘S`, undoable from the
    tray; questions and answers included), or drop another file on the panel.
  - Feels quick: a **Quick look** with three telling sentences from the document appears the moment
    it is read, the model wakes up while a document is still being dragged in, and a file dropped
    again unchanged comes back instantly (kept in memory only, until the app quits).
  - Runs in its own helper process (`flipfile-ai`), so the app keeps launching on every macOS
    version; the slice only appears where Apple Intelligence can run.

### Changed

- **Update check**: checking, "up to date" and errors show as a small pill under the circle, and an
  available update as a glass card; nothing dims the window or its transparent corners any more.

## [0.5.2] - 2026-11-05

### Fixed

- **PowerPoint → PDF (built-in engine)**:
  - Fonts embedded in the presentation (PowerPoint's "Embed fonts in the file", Canva and
    Google Slides exports) are now used, so slides keep their typeface where it is not installed.
  - Titles the author's app fit on one line no longer break onto a second line that overlaps the
    text below when they come out slightly wider (e.g. the original app kerned them).
  - Text boxes set not to wrap keep each line whole and stay centred or right-aligned in their box.

## [0.5.1] - 2026-11-05

### Added

- **In-App Auto-Updater (`tauri-plugin-updater`)**:
  - Automatically checks GitHub Releases for new updates with cryptographically signed releases (Minisign).
  - Background update check on startup and manual "Check for Updates…" via menu bar/tray and Ring Workshop.
  - One-click background download and automatic application relaunch.
- **Full Catalog Expansion in README**:
  - Detailed format tables covering all 75+ formats, tools, and conversion engines across Photos, Office, Data, Video, and Audio.

## [0.5.0] - 2026-11-05

### Added

- **PowerPoint conversions (`SLIDES` / `.pptx`)**:
  - **PowerPoint → PDF / images**: built-in `.pptx` reader and Typst slide renderer (4 slides per
    run) with slide → layout → master → theme inheritance, linear-RGB theme colour modifiers,
    ~70 DrawingML preset geometries and custom paths, picture fills clipped to shapes, arrowheads,
    rotated/flipped groups, SmartArt drawings, auto-fitted text, bullets/numbering and styled
    tables. Uses Microsoft PowerPoint or LibreOffice when installed, built-in engine otherwise
    (`.ppt` and `.odp` use PowerPoint or LibreOffice).
  - **PowerPoint → Word handout (`.docx`)**: printable A4 handout with each slide's image, title
    and speaker notes (2 slides per page for 16:9 decks).
  - **PowerPoint → outlines (`MD`, `TXT`, `HTML`, `RTF`, `EPUB`, `ODT`)**: slide titles, nested
    lists, tables and speaker notes in reading order.
  - **PDF, photos, documents & spreadsheets → PowerPoint (`.pptx`)**: PDF pages become slides;
    single photos become 16:9 slides and multiple photos combine into one deck (`_merged.pptx`);
    Word/Markdown/TXT/HTML/RTF/EPUB/ODT headings become slides; Excel/CSV/TSV/JSON/YAML/XML tables
    split across slides with repeating headers.
- **Ring Workshop** (`⌘,` / `Ctrl+,` or tray menu *Ring Workshop…*): a resizable panel to
  customise and reorder the rings.
- **Video & Music rooms**: audio and video conversion (`MP4`, `MOV`, `WEBM`, `MKV`, `AVI`, `MP3`,
  `M4A`, `WAV`, `FLAC`, `OGG`, `OPUS`, `AIFF`), video compression, muting, GIF clips, resizing and
  audio tools (trim silence, normalise, voice/mono, extract audio) via `ffmpeg` when installed and
  macOS's built-in `afconvert`/`avconvert` otherwise.
- **Office & Data rooms**: Markdown, plain text, HTML, RTF, ODT and EPUB conversions between each
  other and to Word/PDF/images; spreadsheets, CSV, TSV, JSON, YAML, XML, SQL and Markdown tables
  between each other; spreadsheets to Word.
- **Pro / 3D photo formats**: `TGA`, `QOI`, `EXR`, `HDR`, `PPM` and `SVG` output; `PSD`, JPEG 2000
  and camera RAW input through the system codecs.
- Stress tests (hostile, broken and extreme inputs against every format; ~3,000
  conversions, none may crash, hang or leave junk behind) and a benchmark suite
  (`npm run stress`, `npm run bench`).

### Changed

- **Faster conversions, measured on 12 MP photos** (`npm run bench`): resizing 2x faster (SIMD
  Lanczos3), target-size compression 2.5x, PDF pages to JPG 4.4x and to PNG 1.7x (pages are
  encoded on every core), HEIC to JPG 2.4x (pixels come straight from ImageIO instead of
  through a PNG), JPG to HEIC 2x, OCR and background removal skip a PNG per image.
- **Much less memory**: images are no longer copied two or three times on their way to the
  encoder (a 48 MP photo to JPG peaks at 185 MB instead of 526 MB, a batch of 24 photos at
  540 MB instead of 1.2 GB); batches take their share of a memory budget (a quarter of the
  computer's RAM), so huge photos convert only as many at once as fit; merged PDFs are
  written page by page.
- Fonts used for Word/Excel → PDF are memory-mapped instead of read: the app no longer keeps
  ~190 MB (Apple Color Emoji, a fallback font) in memory after the first conversion.
- A bug that panics while converting one odd file now fails that file only, instead of
  closing the app (release builds unwind on panic; the app is 5.5 MB larger for it).
- **Encoders adapt to the picture** (measured with SSIMULACRA2, at the same perceived
  quality): screenshots, documents and logos are told apart from photos in 2 ms.
  - AVIF is written by macOS's own encoder: 3-4x faster on photos (files ~5% larger at the
    same quality), 24-58% smaller on screenshots, documents, gradients and logos. Elsewhere
    rav1e encodes those at speed 8 (40% smaller than speed 9).
  - JPEG at the size-first qualities (Balanced, Smaller File, Compress, target sizes) stores
    colour at half resolution (4:2:0, as cameras do) with quantisation tables tuned for
    MS-SSIM: 3% smaller than before on photos, 12-28% on screenshots, documents and
    gradients. High and Best keep full colour resolution.
  - WEBP uses libwebp's *picture* tuning for screenshots, documents and logos (4% smaller).
  - Gray images (rendered text pages, black-and-white scans) are written with one channel:
    PDF pages to PNG 32% smaller, to JPG 9% smaller.
  - Compress on PNGs of 8 MP and more is 40% faster (one deflate level lower, +0.6%).
  - Compress to a target size finds the WEBP quality with libwebp's fast mode, then encodes
    once with the best one.
- **Excel → PDF typesets runs of 4 pages side by side** and puts them together into one PDF,
  with each cell's font and settings written once per document instead of per cell
  (pixel-identical): a 3,000-row workbook takes 0.6 s and 272 MB instead of 0.9 s and 677 MB,
  a 15,000-row one 3 s and 1.1 GB instead of 6 s and 2.4 GB. At most four layouts run at once
  in the whole app (more only slow each other down).
- Dropping or pasting Office documents or PDFs starts scanning the computer's fonts while you
  pick a format, so the first conversion doesn't wait for it.

### Fixed

- iPhone photos (Display P3) converted from HEIC had slightly dull colours: they are now
  converted to sRGB (pure red came out as 232, 52, 35).
- Memory grew by ~12 MB with every Word or Excel document converted and was only given back
  when the app quit (Typst's cache is now trimmed after every document).
- Converting an image wider or taller than 16,383 px to WEBP closed the app.
- Square 1:1 on a very wide panorama could allocate a canvas of many gigabytes; squares are
  now at most 16,384 px a side.
- Two files with the same name converted in one batch (`photo.png` and `photo.jpg` to WEBP)
  could both write the same output file.
- A failed conversion could leave an empty or half-written file behind.
- Word OCR now falls back to the fast recogniser when macOS' accurate one fails (it can
  break, e.g. after the disk was full).
- Images with an embedded colour profile (Mac screenshots and iPhone JPEGs are Display P3;
  also TIFF, whose profile was never read) came out with dull colours: they are converted to
  sRGB.

## [0.3.0] - 2026-11-03

### Added

- **Category Rooms**: dropping or pasting files now opens a category lobby (**Photo · Office · Video · Music**), with dedicated sub-rings per room and aligned **Back ‹** navigation.
- **Photo → Tools**:
  - **Remove BG** (macOS 14+): offline subject background removal via macOS Vision (`VNGenerateForegroundInstanceMaskRequest`), saved as a transparent PNG (`_nobg.png`).
  - **Compress to target size** (**1 MB · 500 KB · 200 KB · 100 KB**): binary search over encoder quality and progressive resolution scaling to fit strict byte budgets.
  - **Lossless compress**: `oxipng` optimisation for PNG, lossless metadata stripping for JPEG, lossless WebP, and Deflate for TIFF.
  - **Transform**: rotate 90° CW, 90° CCW, 180°, flip horizontal/vertical, and grayscale (B&W).
  - **Square 1:1**: pads non-square photos to a 1:1 square without cropping.
  - **GIF anim**: combines multiple images into a looping animated GIF (`_animated.gif`).
- **HEIC output** (macOS): native HEIC writing via ImageIO (`CGImageDestination`).
- **ICNS & multi-size ICO**: `.ico` files now pack `16, 32, 48, 64, 128, 256` px slices; new **ICNS** output packs `16`–`1024` px slices (`icp4`–`ic10`) for macOS app icons.

### Changed

- **WEBP output is now lossy** (via `libwebp`) and follows the Quality setting, producing compact files instead of oversized lossless WebP.

## [0.2.0] - 2026-11-02

### Added

- **Excel → PDF** (`.xlsx`, `.xlsm`, `.csv`; `.xls`/`.ods` with Excel or LibreOffice).
  Microsoft Excel (Windows) or LibreOffice are used when installed; otherwise a built-in
  engine prints every visible sheet like Excel: page setup, fit to page, print area,
  repeated title rows, page breaks, header/footer, number formats (accounting, Rupiah,
  dates, percentages) in the region's own separators, fonts, fills, borders, merged
  cells, wrapped text and pictures.

### Changed

- README: animated demos of every feature, a download guide, and the details in
  collapsible sections.

## [0.1.2] - 2026-10-30

### Changed

- New logo: two nested "f" strokes, in a clean monochrome palette.
- The app icon follows the system appearance: light by default, dark in dark mode
  (on macOS while the app runs; "Auto" appearance keeps the light icon).
- New menu bar icon (macOS) with the same mark.

## [0.1.1] - 2026-10-27

### Fixed

- macOS: the downloaded app was reported as "damaged and can't be opened". The whole
  bundle is now ad-hoc signed after its resources are added.

### Added

- macOS Intel (x64) build alongside Apple Silicon.

## [0.1.0] - 2026-10-23

First public release.

### Added

- Drag-and-drop conversion between JPG, PNG, WEBP, BMP, TIFF, GIF, ICO, AVIF and PDF.
- HEIC and AVIF input through the operating system's own codecs.
- PDF → images (PDFium), several images → one merged PDF.
- Word → PDF via Word / LibreOffice when installed, otherwise a built-in Typst engine.
- PDF → Word with tables, headers/footers and layout rebuilt from the page geometry.
- OCR of scans and photos into Word (macOS Vision, Windows OCR).
- Resize and compress presets (Option/Alt ring), lossless metadata cleaning.
- Clipboard paste, menu bar / tray with recent conversions and undo, global shortcut.
- Native glass look on macOS.

[Unreleased]: https://github.com/wcksnrdn/flipfile/compare/v0.21.0...HEAD
[0.21.0]: https://github.com/wcksnrdn/flipfile/compare/v0.20.0...v0.21.0
[0.20.0]: https://github.com/wcksnrdn/flipfile/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/wcksnrdn/flipfile/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/wcksnrdn/flipfile/compare/v0.17.0...v0.18.0
[0.17.0]: https://github.com/wcksnrdn/flipfile/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/wcksnrdn/flipfile/compare/v0.15.1...v0.16.0
[0.15.1]: https://github.com/wcksnrdn/flipfile/compare/v0.15.0...v0.15.1
[0.15.0]: https://github.com/wcksnrdn/flipfile/compare/v0.14.1...v0.15.0
[0.14.1]: https://github.com/wcksnrdn/flipfile/compare/v0.14.0...v0.14.1
[0.14.0]: https://github.com/wcksnrdn/flipfile/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/wcksnrdn/flipfile/compare/v0.12.1...v0.13.0
[0.12.1]: https://github.com/wcksnrdn/flipfile/compare/v0.12.0...v0.12.1
[0.12.0]: https://github.com/wcksnrdn/flipfile/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/wcksnrdn/flipfile/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/wcksnrdn/flipfile/compare/v0.9.1...v0.10.0
[0.9.1]: https://github.com/wcksnrdn/flipfile/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/wcksnrdn/flipfile/compare/v0.8.1...v0.9.0
[0.8.1]: https://github.com/wcksnrdn/flipfile/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/wcksnrdn/flipfile/compare/v0.7.1...v0.8.0
[0.7.1]: https://github.com/wcksnrdn/flipfile/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/wcksnrdn/flipfile/compare/v0.6.1...v0.7.0
[0.6.1]: https://github.com/wcksnrdn/flipfile/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/wcksnrdn/flipfile/compare/v0.5.2...v0.6.0
[0.5.2]: https://github.com/wcksnrdn/flipfile/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/wcksnrdn/flipfile/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/wcksnrdn/flipfile/compare/v0.3.0...v0.5.0
[0.3.0]: https://github.com/wcksnrdn/flipfile/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/wcksnrdn/flipfile/compare/v0.1.2...v0.2.0
[0.1.2]: https://github.com/wcksnrdn/flipfile/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/wcksnrdn/flipfile/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/wcksnrdn/flipfile/releases/tag/v0.1.0
