<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="120" alt="Ikon flipfile">

# flipfile

### Jatuhkan file. Arahkan ke format. Selesai.

**Konverter file yang tinggal di desktop Anda sebagai satu lingkaran kaca.**<br>
Foto, PDF, Word, Excel, PowerPoint, data, video, audio, hasil pindaian, dan rekaman,<br>
dikonversi, dikompres, diperbesar, dan ditranskripsi **langsung di komputer Anda**.<br>
Tanpa unggah. Tanpa akun. Tanpa menunggu.

[![Download](https://img.shields.io/github/v/release/wcksnrdn/flipfile?label=download&color=1d1d1f&style=for-the-badge)](https://github.com/wcksnrdn/flipfile/releases/latest)
[![Downloads](https://img.shields.io/endpoint?url=https%3A%2F%2Fflipfile.satria.cloud%2Fbadge%2Fdownloads&style=for-the-badge)](https://github.com/wcksnrdn/flipfile/releases)
[![Build](https://img.shields.io/github/actions/workflow/status/wcksnrdn/flipfile/ci.yml?branch=main&label=build&style=for-the-badge)](https://github.com/wcksnrdn/flipfile/actions/workflows/ci.yml)
[![Homebrew](https://img.shields.io/badge/Homebrew-wcksnrdn%2Ftap-f5f5f7?logo=homebrew&logoColor=1d1d1f&style=for-the-badge)](https://github.com/wcksnrdn/homebrew-tap)
[![Winget](https://img.shields.io/badge/Winget-wcksnrdn.flipfile-f5f5f7?logo=windows&logoColor=0078d4&style=for-the-badge)](https://github.com/microsoft/winget-pkgs/pull/471276)
[![License: MIT](https://img.shields.io/badge/license-MIT-6e6e73?style=for-the-badge)](LICENSE)
[![Featured in Open Source macOS Apps](https://img.shields.io/badge/featured%20in-Open%20Source%20macOS%20Apps-f5f5f7?logo=awesomelists&logoColor=fc60a8&style=for-the-badge)](https://github.com/serhii-londar/open-source-mac-os-apps)

![macOS](https://img.shields.io/badge/macOS-Apple%20Silicon%20%26%20Intel-f5f5f7?logo=apple&logoColor=1d1d1f)
![Windows](https://img.shields.io/badge/Windows-10%20%26%2011-f5f5f7?logo=windows&logoColor=0078d4)
![Linux](https://img.shields.io/badge/Linux-deb%20%C2%B7%20rpm%20%C2%B7%20AppImage-f5f5f7?logo=linux&logoColor=1d1d1f)
![Offline](https://img.shields.io/badge/100%25-offline-30d158)
![Telemetry](https://img.shields.io/badge/telemetry-none-30d158)

<br>

<img src="docs/media/hero.webp" width="100%" alt="Intro flipfile: kartu foto HEIC dijatuhkan ke lingkaran kaca dan berbalik menjadi JPG, lalu terus berbalik makin cepat, setiap balikan meninggalkan satu kartu, sampai kartu semua format dan alat membentuk dinding dan penghitungnya melewati 150; sebuah gelombang membalik dinding itu dan bagian belakang kartu membentuk logo dan nama flipfile, dengan No uploads, No account, Free & open source; lalu kartu-kartu kembali terlipat menjadi kartu pertama">

<br>

[English](README.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · **Bahasa Indonesia** · [Bahasa Melayu](README.ms.md)

[**Unduh**](#download) &nbsp;·&nbsp; [Yang baru](#whats-new) &nbsp;·&nbsp; [Fitur](#features) &nbsp;·&nbsp; [Cara pakai](#how-to-use) &nbsp;·&nbsp; [Format](#supported-formats) &nbsp;·&nbsp; [Privasi](#privacy--security) &nbsp;·&nbsp; [FAQ](#faq) &nbsp;·&nbsp; [Situs web](https://flipfile.satria.cloud)

</div>

> [!NOTE]
> Ini terjemahan dari [README bahasa Inggris](README.md) dan bisa tertinggal dari versi terbarunya. Nama tombol, menu, dan irisan cincin ditulis dalam bahasa Inggris, persis seperti yang tampil di aplikasi.

<br>

<a id="whats-new"></a>

## Yang baru di 0.16

> [!TIP]
> **PDF yang bisa dicari.** Jatuhkan PDF hasil pindaian, atau foto dokumen, ke **Searchable** (Office → PDF Tools, macOS dan Windows), dan teksnya bisa dicari, dipilih, dan disalin, dengan tampilan halaman persis seperti sebelumnya.

- **Alat PDF baru**: **Numbers** di setiap halaman, **Watermark** dengan kata-kata Anda sendiri, dan **Pages** untuk mengurutkan ulang, memutar, atau membuang halaman di kartu di samping lingkaran. PDF yang digabung tetap menyimpan formulir isian dan bookmark-nya. [Selengkapnya ↓](#office-word-excel-powerpoint)
- **Liquid glass** *(macOS)*: lingkarannya kini kaca bening, dan Ring Workshop punya kaca sungguhan di belakangnya.
- **Ring Look** *(macOS)*: tema warna di Ring Workshop (Midnight, Ocean, Violet, Rose, Sunset, Forest, atau warna Anda sendiri), serta seberapa buram irisannya dan seberapa gelap Workshop-nya.
- **Show in Dock** *(macOS)*: hapus centangnya di menu bar dan flipfile hanya tinggal di menu bar. Diminta oleh [@beckermattan](https://github.com/beckermattan).

Rincian lengkap ada di [CHANGELOG](CHANGELOG.md) (bahasa Inggris).

<br>

## Kenapa flipfile

<table>
<tr>
<td width="33%" valign="top">

### 🔒 Privat sejak awal
Setiap konversi berjalan di komputer Anda. File tidak pernah keluar dari sana, tidak ada akun dan tidak ada telemetri, dan semuanya tetap jalan saat Wi-Fi mati.

</td>
<td width="33%" valign="top">

### ⚡ Instan
Tanpa unggah, tanpa antrean, tanpa "unduhan Anda akan dimulai dalam 30 detik". Seret ke lingkaran, arahkan ke format, lepaskan. Hasilnya muncul di sebelah file aslinya.

</td>
<td width="33%" valign="top">

### 🧰 Serba bisa
150+ format dan alat: HEIC dari iPhone, PDF ⇄ Word, Excel dan PowerPoint → PDF, format data, video, audio, OCR, kompres, perbesar gambar, hapus latar, subtitle, dan transkrip.

</td>
</tr>
<tr>
<td width="33%" valign="top">

### ✦ AI di komputer Anda
**Transcribe** (Whisper), **AI Upscale** (berbasis Real-ESRGAN + pemulihan wajah) dan **AI Summary** (Apple Intelligence) berjalan secara lokal. Tanpa kredit, tanpa cloud, tanpa watermark.

</td>
<td width="33%" valign="top">

### 🖨️ Office yang tampil seperti Office
Word, Excel, dan PowerPoint menjadi PDF yang mirip aslinya, **tanpa perlu instal apa pun**: flipfile punya mesin tata letak sendiri, dan memakai Office atau LibreOffice kalau Anda memilikinya.

</td>
<td width="33%" valign="top">

### 💸 Gratis dan open source
Berlisensi MIT, dibangun terbuka oleh GitHub Actions, dengan checksum dan bukti build bertanda tangan untuk setiap installer. Mac, Windows, dan Linux.

</td>
</tr>
</table>

<details>
<summary><b>flipfile vs. konverter online</b></summary>

| | **flipfile** | Konverter online pada umumnya |
|---|---|---|
| Ke mana file Anda pergi | Tidak ke mana-mana: dikonversi di komputer Anda | Diunggah ke server orang lain |
| Akun, pendaftaran | Tidak ada | Sering wajib untuk file besar |
| Batas menit gratis, ukuran file, kuota harian | Tidak ada | Umum |
| Antrean dan menunggu | Tidak ada | Umum di paket gratis |
| Watermark dan iklan | Tidak ada | Umum |
| Bisa offline | Ya | Tidak |
| Harga | Gratis (MIT) | Gratis terbatas, lalu berlangganan |

</details>

<br>

## Lihat cara kerjanya

<table>
<tr>
<td width="50%" valign="top">

**Seret, arahkan, lepaskan**<br>
<sub>Gerakkan ke arah format, irisannya menyala, lepaskan. Hasilnya muncul di sebelah file aslinya.</sub>

<img src="docs/media/drag.webp" width="100%" alt="Menyeret foto HEIC ke flipfile dan melepaskannya di JPG">

</td>
<td width="50%" valign="top">

**Kompres, dengan ukuran terlihat di depan**<br>
<sub>Tahan ⌥ Option / Alt saat menyeret: pilih tingkat dan lihat ukuran hasilnya sebelum Anda melepaskan.</sub>

<img src="docs/media/compress.webp" width="100%" alt="Menahan Option menampilkan cincin kompres; foto jadi 85% lebih kecil">

</td>
</tr>
<tr>
<td width="50%" valign="top">

**Satu batch sekaligus**<br>
<sub>Pilih sepuluh foto, jatuhkan bersamaan, lihat semuanya selesai satu per satu.</sub>

<img src="docs/media/batch.webp" width="100%" alt="Sepuluh foto dikonversi ke WEBP sekaligus, masing-masing mendapat tanda centang">

</td>
<td width="50%" valign="top">

**PDF → Word yang bisa diedit**<br>
<sub>Tabel, kolom, header, dan gambar disusun ulang, bukan ditempel sebagai gambar.</sub>

<img src="docs/media/pdf.webp" width="100%" alt="PDF yang dikonversi ke Word dan dibuka, dengan tabel dan dua kolomnya disorot">

</td>
</tr>
<tr>
<td width="50%" valign="top">

**Pindaian dan foto → teks**<br>
<sub>WORD OCR membaca struk dan halaman pindaian dengan pengenal teks bawaan komputer Anda.</sub>

<img src="docs/media/ocr.webp" width="100%" alt="Foto struk diubah menjadi dokumen Word yang bisa diedit">

</td>
<td width="50%" valign="top">

**Jalan tanpa internet**<br>
<sub>Matikan Wi-Fi: semuanya tetap terkonversi, karena tidak ada yang pernah diunggah.</sub>

<img src="docs/media/offline.webp" width="100%" alt="Mematikan Wi-Fi dari menu bar">

</td>
</tr>
</table>

<br>

<a id="features"></a>

## Fitur

| | Fitur | Fungsinya | Berjalan di |
|---|---|---|---|
| 🗜️ | [**Tingkat kompres**](#compress-levels) | Foto, PDF, Word/Excel/PowerPoint, OpenDocument, EPUB, GIF, video, dan rekaman, empat tingkat, ukuran terlihat sebelum dijatuhkan | macOS · Windows *(Linux: preset di tray)* |
| 🎙️ | [**Transcribe**](#transcribe) | Rekaman dan video → subtitle SRT/VTT/ASS, lirik tersinkron LRC, atau transkrip TXT, Word, Markdown, 99 bahasa; file subtitle dikonversi antarformat | macOS · Windows · Linux |
| 🗂️ | [**Arsip**](#archives) | File dan folder → ZIP, 7Z, TAR.GZ, TAR.XZ, TAR.ZST, TAR.BZ2; ekstrak ZIP, 7Z, RAR, TAR, GZ, ISO, dan lainnya; ubah satu format arsip ke format lain | macOS · Windows · Linux |
| 🔤 | [**Font**](#fonts) | TTF/OTF ⇄ WOFF ⇄ WOFF2, semua tabel dipertahankan | macOS · Windows · Linux |
| 🔍 | [**AI Upscale**](#ai-upscale) | Foto 2× atau 4× dengan tekstur asli dan wajah HD, dalam warnanya sendiri; dokumen dan tangkapan layar dengan teks yang diketik ulang dengan tajam; foto hitam-putih diberi warna | macOS · Windows · Linux |
| ✦ | [**AI Summary**](#ai-summary) | Dokumen atau rekaman apa pun dijelaskan: judul, poin penting, angka, daftar tugas; ajukan pertanyaan | macOS 26 dengan Apple Intelligence |
| 📄 | [**Office**](#office-word-excel-powerpoint) | Word ⇄ PDF, Excel → PDF, PowerPoint ⇄ PDF/Word/gambar, apa pun → slide | macOS · Windows · Linux |
| 🔤 | [**WORD OCR**](#office-word-excel-powerpoint) | Pindaian dan foto dokumen → Word yang bisa diedit | macOS · Windows |
| 🎨 | [**Photo Editor**](#photo-editor) | Atur, gaya, potong, putar, balik, dan ubah ukuran foto di samping lingkaran, disimpan dalam resolusi penuh | macOS · Windows · Linux |
| 🖼️ | [**Foto**](#photos) | 20 format gambar termasuk HEIC, AVIF, JPEG XL, EXR, RAW; hapus latar, transformasi, persegi, GIF, ICO/ICNS | macOS · Windows · Linux |
| 🎬 | [**Video & audio**](#video--audio) | MP4, MOV, WEBM, MKV, AVI, FLV, klip GIF; bisukan, ambil audio, 1080p/720p; 11 format audio | macOS · Windows · Linux *(sebagian perlu `ffmpeg`)* |
| 🧩 | [**Ring Workshop**](#make-it-yours) | Atur ulang cincin, buat cincin sendiri, ganti profil ruang kerja | macOS · Windows · Linux |

<a id="compress-levels"></a>

### Tingkat kompres

Tahan <kbd>⌥ Option</kbd> (macOS) atau <kbd>Alt</kbd> (Windows) saat menyeret. Cincin menampilkan empat tingkat kompres, **Light · Balanced · Strong · Extreme**, di samping preset ukuran **50% · 1080p · 720p · Original**. Arahkan ke satu tingkat dan lingkaran memberi tahu apa hasilnya **sebelum Anda menjatuhkan**, misalnya `4.2 MB → 610 KB` dan `−85% · Fine detail softens · max 1920 px`; irisan setiap tingkat juga menampilkan perkiraan ukurannya. Tingkat-tingkat ini juga bisa dipasang di cincin mana pun lewat **Ring Workshop** (kategori *Compress*), dan ukurannya tampil dengan cara yang sama, tanpa perlu menahan tombol.

| Tingkat | Foto | PDF *(gambar di dalamnya; teks tetap tajam dan bisa dipilih)* | Word, Excel, PowerPoint, OpenDocument *(gambar di dalamnya, sesuai ukuran tampilnya)* | EPUB | GIF animasi | Video (MP4) | Rekaman (M4A) |
|---|---|---|---|---|---|---|---|
| **Light** | Terlihat sama | Gambar 200 dpi | Gambar 200 dpi | Gambar hingga 2400 px | Semua frame, warna persis | Terlihat sama, hingga 1080p | 160 kbps |
| **Balanced** | Sulit dibedakan | Gambar 150 dpi | Gambar 150 dpi | Gambar hingga 1800 px | Warna lebih sedikit | Sedikit lebih lembut, hingga 1080p | 128 kbps |
| **Strong** | Detail halus melembut, maks. 1920 px | Gambar 110 dpi | Gambar 110 dpi | Gambar hingga 1400 px | Maks. 480 px | Lebih lembut, 720p | 96 kbps |
| **Extreme** | Jelas lebih lembut, maks. 1280 px | Gambar 72 dpi | Gambar 72 dpi | Gambar hingga 1000 px | Setengah frame, maks. 320 px | Kotak-kotak saat bergerak, 480p | 48 kbps mono |

- **Dokumen tetap dokumen**: `.docx` kembali sebagai `.docx`, dengan teks, gaya, rumus, grafik, makro, dan tata letaknya utuh. Seperti fitur *Compress Pictures* milik Word, setiap gambar diskalakan ke resolusi tingkat itu sesuai ukuran tampilnya di dokumen (termasuk potongannya), foto yang ditempel sebagai PNG menjadi JPEG mulai Balanced (tangkapan layar dan gambar transparan tetap PNG), dan video serta rekaman di presentasi mendapat bitrate tingkat itu. Berlaku untuk DOCX, XLSX, PPTX (serta varian makro dan templatnya), ODT, ODS, ODP, ODG, dan EPUB. Dokumen bertanda tangan digital dibiarkan, karena perubahan apa pun akan merusak tanda tangannya; file lama `.doc`, `.xls`, dan `.ppt` perlu disimpan ke format baru dulu.
- **GIF tetap beranimasi**: frame hanya menyimpan bagian yang berubah, dengan satu palet bersama kalau itu lebih kecil.
- **Camera RAW, PSD, dan JPEG 2000** menjadi JPG di setiap tingkat, di macOS dan Windows (`CR2 → JPG`).
- **Diukur, bukan ditebak**: foto, PDF, dokumen, dan GIF dikompres di memori untuk mendapatkan ukurannya; video dan rekaman (termasuk yang ada di presentasi) dihitung dari durasinya (`≈`, selisih sekitar 5% untuk video di Mac).
- **Tidak pernah lebih besar dari aslinya**: file yang tidak bisa lebih kecil disalin dan ditandai "Already compact". Hasilnya disimpan di sebelah file asli sebagai `name_compressed.ext`.
- **Format Anda dipertahankan bila menguntungkan**: JPG, WebP, AVIF, dan HEIC tetap di formatnya; PNG dan TIFF tetap lossless di Light dan menjadi JPG (WebP bila transparan) mulai Balanced, dan flipfile memberi tahu (`PNG → JPG`).
- **Bawaan di macOS dan Windows**: video dan rekaman di-encode ulang oleh `ffmpeg` jika terpasang, kalau tidak oleh AVFoundation di macOS (encoder perangkat keras, video 1080p 47 detik dalam 2–8 detik) atau Media Foundation di Windows; di Linux perlu `ffmpeg`. Video potret tetap potret.
- **Gelembung merangkum hasilnya** setelah dijatuhkan: ukuran, penghematan, **keuntungan** (ruang yang dihemat, batas unggah dan lampiran yang kini terpenuhi) dan **kompromi**-nya, dengan tombol untuk menampilkan hasilnya.

> Di Windows, menahan Alt saat menyeret dari File Explorer biasanya berarti "buat shortcut"; flipfile selalu hanya membaca file yang diseret dan tidak pernah memindahkan, menautkan, atau mengubah aslinya. Linux tidak punya cincin Option/Alt (Wayland tidak mengizinkan aplikasi membaca tombol yang ditahan saat aplikasi lain sedang aktif): tambahkan tingkat kompres ke sebuah cincin di Ring Workshop sebagai gantinya.

<a id="transcribe"></a>

### Transcribe

Jatuhkan kuliah, rapat, voice note WhatsApp, atau video ke **Music → Transcribe** (atau **Video → Tools → Subtitles**) dan flipfile menuliskan apa yang diucapkan, dalam bahasa yang diucapkan.

- **Subtitle**: **SRT**, **VTT**, atau **ASS**, dinamai sesuai videonya (`lecture.mp4` → `lecture.srt`) sehingga pemutar langsung memakainya. Satu cue per kalimat, kalimat panjang dipotong setelah koma, tidak pernah lebih dari dua baris dan tujuh detik.
- **Lirik tersinkron**: **LRC** untuk pemutar musik, satu baris per kalimat (`song.mp3` → `song.lrc`).
- **File subtitle juga**: jatuhkan file `.srt`, `.vtt`, `.ass`, `.ssa`, `.lrc`, atau `.sbv` YouTube ke cincin yang sama dan file itu dikonversi, bukan ditranskripsi, dengan jeda baris dan huruf miring dipertahankan. UTF-8, UTF-16, dan encoding Windows lama bisa dibaca.
- **Transkrip**: **TXT**, **Word**, atau **Markdown**, dalam paragraf pendek dengan stempel waktu yang meleset paling banyak sekitar sepertiga detik dari kata pertama setiap paragraf (`meeting_transcript.docx`).
- **Hanya ucapan**: hening, musik, dan bising dipotong dulu (Silero VAD), jadi semenit sunyi atau sebuah lagu tidak pernah berubah jadi kalimat karangan.
- **Rekaman apa pun**: MP3, M4A, WAV, FLAC, OGG, dan voice note Opus, AIFF, CAF, serta suara dari MP4, MOV, MKV, dan WebM, dibaca sendiri oleh flipfile; format lain lewat sistem atau `ffmpeg`. Hingga 5 jam.
- **99 bahasa**, dikenali otomatis (Indonesia, Inggris, Jawa, Melayu, Jepang, …). Ia menulis apa yang didengarnya, jadi nama dan istilah bisa tertulis sesuai bunyinya.
- **Lalu intinya**: di Mac dengan Apple Intelligence, jatuhkan rekaman ke **AI ✦** untuk ditranskripsi dan diringkas sekaligus.
- **Privat dan cepat**: model `small` dari [Whisper](https://github.com/openai/whisper) OpenAI (sekitar 190 MB, bagian dari flipfile) berjalan lewat [whisper.cpp](https://github.com/ggml-org/whisper.cpp): di GPU pada Apple silicon, di prosesor pada sistem lain. Lingkaran menampilkan sejauh mana prosesnya.

<sub>macOS 13 Ventura atau lebih baru, Windows 10 atau lebih baru, Linux (prosesor x86-64 perlu AVX2, buatan 2013 ke atas).</sub>

<a id="ai-upscale"></a>

### AI Upscale

Jatuhkan gambar ke **Upscale** (*Photo → Tools*) dan pilih jenisnya. Foto dan tulisan butuh hal yang berlawanan: foto perlu detail digambar, tulisan tidak boleh ada huruf yang dikarang. Jadi ada tiga:

- **Photo 2× · 4×**: foto dibuat lebih besar *dan* lebih bagus, dalam warnanya sendiri.
  - **Warnanya sendiri, sedikit lebih segar**: warnanya tetap warna foto itu; warna yang kusam sedikit lebih hidup dan gambar sedikit lebih jernih, tidak pernah berganti rona.
  - **Tajam dan alami dari dekat**: [Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN) x4plus dipadukan dengan [4xNomos8kSC](https://github.com/Phhofm/models/releases/tag/4xNomos8kSC) (x4plus yang dilatih lebih lanjut dengan foto nyata): daun, kain, dan kulit tetap tajam dan masih terlihat seperti foto saat diperbesar, kompresi JPEG dibersihkan, dan foto yang sedikit buram dipertajam.
  - **Wajah dalam HD**: setiap wajah ditemukan (Vision di Mac, [YuNet](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet) di sistem lain) dan digambar oleh [4xFaceUpSharpLDAT](https://github.com/Phhofm/models/releases/tag/4xFaceUpDAT_Series): mata, bulu mata, alis, rambut, dan kulit yang tajam, sementara kacamata, perhiasan, dan ciri wajah tetap seperti adanya. Wajah kecil atau rusak dipulihkan dulu oleh [RestoreFormer++](https://github.com/wzhouxiff/RestoreFormerPlusPlus).
- **Text 2× · 4×**: dokumen, tangkapan layar, chat, dan poster. Tulisannya dibaca (Vision di Mac, OCR bawaan Windows) dan setiap kata yang terbaca dengan pasti **diketik ulang**, tajam, dengan font, ukuran, ketebalan, dan warna tinta terdekat, di atas latar gambar itu sendiri (baris tabel biru tetap biru). Bintik JPEG dibersihkan dulu ([FBCNN](https://github.com/jiaxi-jiang/FBCNN)); bentuk dan garis diperbesar dengan setia. Sebuah kata hanya diketik ulang bila dua pembacaan sepakat dan itu kata yang nyata (atau angka, tanggal, alamat); kata yang meragukan, huruf bergaya, dan teks yang sangat kecil tetap memakai pikselnya sendiri, dipertajam. Tidak ada kata yang pernah dikarang.
- **Plain 2× · 4×**: hanya diperbesar, dengan tekstur dan wajah, warnanya persis seperti aslinya.

Untuk mewarnai foto hitam-putih atau sepia, jatuhkan ke **Colorize** (*Photo → Tools*): [DDColor](https://github.com/piddnad/DDColor) menambahkan warnanya dan foto tetap menyimpan cahaya, bayangan, dan detailnya sendiri. Foto yang sudah berwarna dibiarkan.

Formatnya sama dengan aslinya (`photo_2x.jpg` tetap JPG, `logo_4x.png` tetap transparan), hasil hingga **200 MP**. Semuanya berjalan di perangkat Anda: Neural Engine dan GPU di Mac, GPU DirectX 12 apa pun di Windows (DirectML), prosesor di Linux.

Upscale Photo menggambar detail yang masuk akal, bukan memulihkan apa yang tidak pernah ditangkap kamera; Upscale Text mengetik ulang kata, jadi fontnya adalah font terbuka atau font sistem yang paling mirip, tidak selalu yang asli.

<sub>Upscale Text mengetik ulang kata di macOS dan Windows; di Linux (belum ada OCR sistem) tulisan diperbesar dengan setia dan dibersihkan.</sub>

<a id="ai-summary"></a>

### AI Summary

Tidak sempat membaca laporan 40 halaman? Jatuhkan ke **AI ✦** di lobi. Panel kaca terbuka di samping lingkaran dan **Apple Intelligence** menjelaskannya di depan mata Anda: jenis dokumennya, judul, satu hal yang perlu diketahui, poin penting, angka penting (jumlah, tanggal, tenggat), daftar tugas dengan siapa dan kapan, serta topiknya.

- **Dokumen apa pun**: PDF, Word, PowerPoint, Excel, Markdown, halaman web, e-book, pindaian dan foto teks, serta rekaman dan video (ditranskripsi dulu).
- **Yang panjang juga**: dibaca bagian demi bagian, dengan catatannya ditampilkan sambil berjalan; sebuah buku diringkas ke bagian-bagian terpentingnya dulu.
- **Tanyakan apa saja**: ketik pertanyaan atau ketuk saran pertanyaan, dan dapatkan jawaban dari dokumen itu sendiri (atau jawaban jujur "dokumen tidak menyebutkannya").
- **Bahasa Anda**: ditulis dalam bahasa dokumennya; sekali klik menerjemahkannya ke bahasa Mac Anda dan kembali.
- **Simpan**: salin (`⌘C`) atau simpan di sebelah file asli sebagai `name_summary.md` (`⌘S`).

<sub>Butuh Mac dengan Apple silicon, macOS 26 atau lebih baru, dan Apple Intelligence yang aktif. Di sistem lain irisannya tidak muncul.</sub>

<a id="office-word-excel-powerpoint"></a>

### Office: Word, Excel, PowerPoint

<img align="right" src="docs/media/excel-to-pdf.webp" width="44%" alt="Laporan laba rugi yang dicetak dari Excel oleh flipfile, dengan format akuntansi Rupiah dan total bergaris bawah ganda">

- **Word → PDF** dengan pembagian halaman seperti Word, **PDF → Word** yang bisa diedit (tabel sungguhan, kolom, header dan footer, nomor halaman otomatis).
- **Excel → PDF** seperti Excel mencetaknya: pengaturan halaman, baris judul berulang, sel gabungan, logo, dan **angka persis seperti yang ditampilkan Excel**, termasuk format akuntansi dan Rupiah, dengan pemisah sesuai wilayah Anda.
- **PowerPoint → PDF / gambar / handout Word** dengan catatan pembicara, dan **apa pun → PowerPoint**: PDF, foto, dokumen, dan tabel menjadi slide.
- **Gabung PDF**: jatuhkan beberapa PDF (dan foto, kalau mau) ke **PDF** dan semuanya menjadi satu PDF, sesuai urutan Anda menjatuhkannya. Halaman disalin apa adanya, jadi teks tetap teks; foto mendapat halaman seukuran dokumen di sekitarnya.
- **WORD OCR**: pindaian dan foto dokumen menjadi Word yang bisa diedit, dibaca oleh pengenal teks bawaan komputer Anda, dengan pindaiannya tetap di belakang teks sehingga stempel dan tanda tangan tetap ada.
- **Dokumen dan data**: Markdown, TXT, HTML, RTF, EPUB, ODT; Excel, CSV, TSV, JSON, YAML, XML, SQL, dan tabel Markdown, ke arah mana pun.
- **Alat PDF** (Office → PDF): **Split** setiap halaman menjadi PDF sendiri, **Rotate** semua halaman seperempat putaran (tidak ada hal lain di file yang berubah), ambil **Images** di dalamnya (foto keluar sebagai JPEG persis seperti yang tersimpan di PDF, logo yang ada di setiap halaman cukup sekali), dan **Unlock** PDF yang bisa dibuka bebas tetapi melarang cetak atau salin. PDF yang butuh kata sandi untuk dibuka tetap terkunci. Beberapa PDF yang dijatuhkan ke **PDF** digabung, beserta formulir isian dan bookmark-nya.
- **Searchable** (Office → PDF): PDF hasil pindaian, atau foto dokumen, menjadi PDF yang teksnya bisa dicari, dipilih, dan disalin. Setiap kata dikenali oleh pengenal teks bawaan komputer Anda dan ditulis tak terlihat di atas pindaian, jadi halamannya tampak persis seperti sebelumnya *(macOS dan Windows)*.
- **Numbers** dan **Watermark** (Office → PDF): setiap halaman diberi nomor di bagian bawah, atau kata-kata Anda sendiri ("CONFIDENTIAL", "DRAFT") melintang di setiap halaman, tipis dan tembus pandang. Keduanya tetap tegak di halaman yang diputar.
- **Pages** (Office → PDF): halaman-halaman PDF terbuka di kartu di samping lingkaran; seret untuk mengubah urutan, putar, atau buang sebagian, lalu simpan sebagai PDF baru di sebelah file asli. Setiap halaman dipertahankan apa adanya, dengan teks, tautan, dan kolom formulirnya.

Microsoft Office atau LibreOffice dipakai bila terpasang; kalau tidak, mesin milik flipfile sendiri (dibangun di atas [Typst](https://typst.app) dan PDFium) yang mengerjakannya. **Tidak perlu instal apa pun.** [Detail mesin (bahasa Inggris) ↓](README.md#office-in-detail)

<br clear="right">

<a id="photos"></a>

### Foto

- **20 format**, baca dan tulis: JPG, PNG, WebP, HEIC, AVIF, JPEG XL, TIFF, BMP, GIF, ICO, ICNS, TGA, EXR, HDR, QOI, PPM, SVG; baca PSD, JPEG 2000, dan camera RAW.
- **Remove BG** *(macOS 14+)*: objek dipotong menjadi PNG transparan oleh macOS Vision, secara offline.
- **Kompres ke target** (1 MB · 500 KB · 200 KB · 100 KB) atau **tanpa kehilangan kualitas**, **transformasi** (putar, balik, skala abu-abu), **Square 1:1** (latar putih untuk JPG/BMP, transparan untuk lainnya), **GIF animasi** dari beberapa foto, **Slides** dari foto, **Clean EXIF** (data GPS dan kamera dihapus, tanpa mengurangi kualitas untuk JPG dan PNG).
- **Animasi tetap beranimasi**: GIF, WebP, atau PNG animasi yang dikonversi ke GIF, WEBP, atau PNG menyimpan setiap frame dan waktunya (GIF animasi sebagai WebP biasanya hanya sebagian kecil ukurannya; PNG menjadi APNG).
- **Warna tetap tepat**: foto Display P3 (iPhone, tangkapan layar Mac) dikonversi ke sRGB agar tampil sama di mana saja.

<a id="photo-editor"></a>

### Photo Editor

Jatuhkan foto ke **Edit** (cincin *Photo*) dan foto itu terbuka di kartu di samping lingkaran.

- **Adjust**: kecerahan, kontras, saturasi, dan kehangatan, masing-masing di jalur yang memperlihatkan efeknya. Klik dua kali pada slider untuk mengatur ulang.
- **Looks**: Vivid, Bright, Warm, Cool, Dramatic, Fade, Mono, dan Noir, masing-masing dipratinjau di foto Anda. Sebuah look mengatur slider, jadi Anda bisa menyempurnakannya.
- **Crop & Rotate**: seret sudutnya, atau kunci bentuknya (Square, 4:5, 3:4, 2:3, 9:16, 4:3, 3:2, 16:9, rasio asli); putar dan balik, dan potongannya ikut.
- **Resize**: lebar atau tinggi yang tepat, 75 / 50 / 25 %, atau sisi terpanjang (3840 · 2560 · 1920 · 1280 · 1080 px). Foto mengecil di layar untuk menunjukkan ukuran barunya, dan tidak pernah diperbesar.
- **Undo / redo** (<kbd>⌘ Z</kbd> / <kbd>⇧ ⌘ Z</kbd>, di Windows dan Linux <kbd>Ctrl Z</kbd> / <kbd>Ctrl Y</kbd>), tahan <kbd>\\</kbd> atau **Hold to compare** untuk melihatnya sebelum diatur, **Cancel** bertanya dulu sebelum membuang hasil edit.
- **Save** menulis `photo_edited.jpg` di sebelah file asli, dalam resolusi penuh dan formatnya sendiri (HEIC, PNG dengan transparansi, WebP...; camera RAW dan PSD menjadi JPG); lingkaran menampilkan **Saved**, klik untuk menampilkan filenya. <kbd>⌘ S</kbd> / <kbd>Ctrl S</kbd> menyimpan dan Anda bisa lanjut mengedit.
- **S · M · L** dan pegangan di sudut mengatur ukuran editor, dan ukurannya diingat.

Pratinjau dihitung dengan perhitungan yang sama dengan foto yang disimpan, jadi yang Anda lihat itulah yang Anda dapat.

<a id="video--audio"></a>

### Video & audio

- **Video**: MP4, MOV, WEBM, MKV, AVI, FLV, dan **klip GIF**; **Mute**, **ambil audio**, **1080p / 720p**, **Compress**, **Subtitles**.
- **Audio**: MP3, WAV, M4A (AAC), FLAC, OGG, AIFF, OPUS, AAC, CAF, ALAC, WMA; jatuhkan video ke format audio mana pun untuk mengambil suaranya.
- **Bawaan selama sistem mendukung**: `ffmpeg` dipakai bila ada (semua format dan alat). Tanpa itu, macOS mengonversi WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF, MP4, dan MOV serta mengerjakan Mute, 1080p, 720p, dan Compress sendiri; Windows mengerjakan MP4, Mute, 1080p, 720p, dan Compress. Konversi audio lain di Windows, serta video dan audio di Linux, perlu `ffmpeg`.

<a id="archives"></a>

### Arsip

Jatuhkan file atau seluruh folder ke **Files** di lobi.

- **Kemas**: **ZIP**, **7Z**, **TAR.GZ**, dan di bawah **More** ada TAR, TAR.XZ, TAR.ZST, dan TAR.BZ2. Semua yang dijatuhkan masuk ke satu arsip di sebelahnya: `Photos.zip` untuk folder, `report.zip` untuk satu file, `Archive.zip` untuk beberapa. Folder tetap menyimpan struktur, waktu modifikasi, izin, dan tautannya; `.DS_Store` dan `Thumbs.db` tidak diikutkan. ZIP mengompres setiap file di core-nya sendiri dan menyimpan foto, video, serta file lain yang sudah terkompres apa adanya; 7Z memakai LZMA2 di semua core.
- **Ekstrak**: ZIP (termasuk Deflate64, BZip2, LZMA, XZ, Zstandard), 7Z, TAR, TAR.GZ, TAR.XZ, TAR.ZST, TAR.BZ2, TAR.LZ, dan file tunggal `.gz`, `.xz`, `.zst`, `.bz2`, dibaca sendiri oleh flipfile. RAR, ISO, CAB, XAR, CPIO, dan DEB dibuka dengan pengarsip yang sudah ada di sistem (macOS, dan Windows 11 untuk RAR). Arsip berisi satu file atau folder memberi Anda file atau folder itu; selain itu sebuah folder dengan nama arsipnya.
- **Konversi**: jatuhkan arsip ke format arsip lain dan isinya dipindahkan apa adanya (`photos.rar` → `photos.zip`).
- **Kata sandi**: **ZIP · password** (di cincin Files) dan **7Z · password** (di bawah More) mengunci yang Anda jatuhkan dengan AES-256; 7Z juga menyembunyikan nama-nama filenya. flipfile meminta kata sandi dua kali dan tidak pernah menyimpannya. Arsip yang dijatuhkan ke sana mendapat salinan terkunci (`photos_locked.zip`). **Extract** menanyakan kata sandi ZIP atau 7Z yang terkunci, dan bertanya lagi kalau salah. Penerima membuka ZIP AES dengan flipfile, 7-Zip, WinRAR, atau Keka; pengekstrak bawaan macOS dan Windows versi lama hanya membaca skema lama ZipCrypto.
- **Aman untuk unduhan apa pun**: tidak ada yang ditulis di luar folder tujuan (tidak ada "zip slip"), tautan yang mengarah ke luar dibuang, arsip yang akan memenuhi disk dihentikan, dan tidak ada sisa ekstraksi setengah jadi kalau gagal. Arsip berkata sandi dilaporkan sebagai arsip berkata sandi.

<a id="fonts"></a>

### Font

**Files → Fonts** mengubah font desktop menjadi font web dan sebaliknya: **WOFF2** (paling kecil, untuk situs web), **WOFF**, atau **TTF/OTF** untuk dipasang. Kerangka TrueType ditulis ulang seperti yang dirancang untuk WOFF2 (transformasi yang sama dengan encoder Google), jadi TTF 400 KB biasanya menjadi sekitar 140 KB. Setiap tabel kembali tanpa diubah, jadi hinting, kerning, sumbu variabel, dan glyph berwarna tetap utuh. Format desktop mengikuti kerangka fontnya: TrueType menjadi `.ttf`, PostScript (CFF) menjadi `.otf`. Koleksi font (`.ttc`) tidak dikonversi.

<a id="make-it-yours"></a>

### Jadikan milik Anda

- **Ring Workshop** (<kbd>⌘ ,</kbd> / <kbd>Ctrl ,</kbd>): atur ulang setiap cincin, atau beralih ke **Direct Ring** berisi 3–10 slot yang langsung terbuka. Profil bawaan (*Designer & Web*, *Developer & Data*, *Office & Docs*, *Creator & Media*) dan profil Anda sendiri.
- **Tempel** gambar atau file yang disalin dengan <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd>; **tampilkan atau sembunyikan** flipfile dari mana saja dengan <kbd>⌘ ⇧ K</kbd> / <kbd>Ctrl ⇧ K</kbd>.
- **Menu bar / tray**: **Keep on Top** (lingkaran tetap di atas jendela lain), **Show in Dock** (macOS), konversi terbaru, **Undo** (hasil dipindahkan ke Tempat Sampah, jadi bisa dipulihkan), ukuran dan kualitas bawaan.
- **Pembaruan sekali klik**, bertanda tangan dan terverifikasi, dari dalam aplikasi.
- **Kaca bawaan sistem**: Liquid Glass bening di macOS 26, dengan tema warna di Ring Workshop; di Windows dan Linux lingkaran yang hampir solid, sehingga labelnya tetap terbaca di atas jendela apa pun.

<br>

<a id="download"></a>

## Unduh

Ambil versi terbaru dari **[Releases](https://github.com/wcksnrdn/flipfile/releases/latest)** (sekitar 600 MB, di Linux hingga 700 MB: sebagian besar adalah model AI untuk memperbesar gambar, mewarnai, dan transkripsi).

| Komputer Anda | Instal |
|---|---|
| **macOS** (Apple silicon & Intel) | `brew install wcksnrdn/tap/flipfile` |
| **Windows** 10 / 11 | `winget install wcksnrdn.flipfile` · atau `flipfile_x.y.z_x64-setup.exe` |
| Mac dengan Apple silicon (M1–M4) | `flipfile_x.y.z_aarch64.dmg` |
| Mac dengan Intel | `flipfile_x.y.z_x64.dmg` |
| **Linux** | Debian/Ubuntu `.deb` · Fedora `.rpm` · distro apa pun `.AppImage` |

Atau dengan satu baris:

```bash
# macOS & Linux
curl -fsSL https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.sh | sh
```

```powershell
# Windows 10 / 11 (PowerShell)
irm https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.ps1 | iex
```

<details>
<summary><b>Pembukaan pertama: "can't be verified" atau "Windows protected your PC"</b></summary>

flipfile belum dinotarisasi oleh Apple atau ditandatangani untuk Windows (itu butuh sertifikat berbayar), jadi pembukaan pertama perlu satu klik tambahan:

- **macOS**: buka flipfile, klik **Done**, lalu buka **System Settings → Privacy & Security** dan klik **Open Anyway**. Cukup sekali.
- **Windows**: klik **More info → Run anyway**.
- **Linux**: `sudo apt install ./flipfile_*.deb`, `sudo dnf install ./flipfile-*.rpm`, atau `chmod +x` file AppImage lalu jalankan.

</details>

<details>
<summary><b>Verifikasi unduhan Anda</b></summary>

Peringatan di atas berarti belum ada sertifikat berbayar, bukan berarti ada yang ditandai berbahaya. Anda bisa memeriksa filenya sendiri:

- **Bukti build**: setiap installer dibangun oleh GitHub Actions dari commit bertag dan membawa atestasi bertanda tangan. `gh attestation verify flipfile_x.y.z_aarch64.dmg --repo wcksnrdn/flipfile` menunjukkan workflow dan commit yang membuatnya, dan gagal bila filenya diubah.
- **Checksum**: bandingkan dengan `SHA256SUMS.txt` di halaman rilis menggunakan `shasum -a 256 -c SHA256SUMS.txt --ignore-missing` (Windows: `certutil -hashfile <file> SHA256`).
- **Uji offline**: matikan Wi-Fi; semua fitur tetap berjalan.

Detailnya di [SECURITY.md](SECURITY.md#verify-your-download) (bahasa Inggris).

</details>

<br>

<a id="how-to-use"></a>

## Cara pakai

1. **Seret** file ke lingkaran kaca. **Lobi** terbuka di sekelilingnya: **Photo · Office · Video · Music · Files** (dan **AI ✦** di Mac dengan Apple Intelligence).
2. **Arahkan** ke sebuah ruang untuk masuk, lalu ke format atau alat. Setiap irisan **Back ‹** ada tepat di tempat Anda masuk, jadi kembali cukup dengan satu gerakan kecil.
3. **Lepaskan.** Hasilnya muncul di sebelah file aslinya. Klik lingkaran untuk menampilkannya.

Tahan <kbd>⌥ Option</kbd> / <kbd>Alt</kbd> saat menyeret untuk menampilkan **tingkat kompres** dan preset ukuran.

<details>
<summary><b>Setiap cincin, irisan demi irisan</b></summary>

| Cincin | Irisan |
|---|---|
| **Lobi** | **Photo** · **Office** · **Video** · **Music** · **Files** · **AI ✦** *(ringkasan, macOS)* |
| **Photo** | JPG · PNG · WEBP · HEIC · PDF · **Edit** *(Photo Editor)* · **Formats •••** · **Tools ✦** · Back ‹ |
| **Photo → Formats** | AVIF · TIFF · GIF · BMP · ICO *(multi)* · ICNS *(macOS)* · **Pro / 3D •••** · Back ‹ |
| **Photo → Formats → Pro / 3D** | JPEG · TGA *(game)* · EXR *(32f HDR)* · HDR *(RGBE)* · QOI *(cepat)* · JXL *(lossless)* · PPM *(netpbm)* · SVG *(embed)* · Back ‹ |
| **Photo → Tools** | **Compress** *(ukuran target)* · **Remove BG** *(macOS)* · **Upscale** *(Photo · Text · Plain, 2× / 4×)* · **Colorize** *(hitam-putih)* · **Transform** · **Square 1:1** · **GIF anim** · **Slides** *(pptx)* · **Clean EXIF** · Back ‹ |
| **Photo → Tools → Compress** | Auto · 1 MB max · 500 KB max · 200 KB max · 100 KB max · Lossless · Back ‹ |
| **Photo → Tools → Transform** | Rotate 90° › · Rotate ‹ 90° · Rotate 180° · Flip horiz · Flip vert · B&W gray · Back ‹ |
| **Office** | PDF · WORD *(docx)* · **WORD OCR** · EXCEL *(xlsx)* · **SLIDES** *(pptx)* · CSV · **Docs •••** · **Data •••** · **PDF Tools ✦** · Back ‹ |
| **Office → Docs** | MD · TXT · HTML · RTF · EPUB · ODT · Back ‹ |
| **Office → Data** | JSON · TSV · YAML · XML · SQL *(insert)* · MD *(tabel)* · Back ‹ |
| **Office → PDF Tools** | Split *(halaman)* · Rotate *(90° ›)* · Images *(ambil)* · Unlock *(tanpa batasan)* · Searchable *(OCR)* · Numbers · Watermark · Pages *(atur)* · Back ‹ |
| **Video** | MP4 · MOV · WEBM · MKV · AVI · **GIF** *(klip)* · **Tools ✦** · Back ‹ |
| **Video → Tools** | **Compress** · **Mute** · **Audio** *(ambil)* · **1080p** · **720p** · FLV · **Subtitles ✦** · Back ‹ |
| **Music** | MP3 · WAV · M4A *(AAC)* · FLAC · OGG · **More •••** · **Transcribe ✦** · Back ‹ |
| **Music → More** | AIFF · OPUS · AAC · CAF · ALAC *(lossless)* · WMA · Back ‹ |
| **Transcribe** / **Subtitles** | SRT *(subtitle)* · VTT *(subtitle web)* · LRC *(lirik)* · ASS *(bergaya)* · TXT *(transkrip)* · WORD *(transkrip)* · MD *(catatan)* · Back ‹ |
| **Files** | ZIP · 7Z *(terkecil)* · TAR.GZ · **Extract** *(unzip)* · ZIP *(password)* · **More •••** · **Fonts** · Back ‹ |
| **Files → More** | TAR *(polos)* · TAR.XZ *(kecil)* · TAR.ZST *(cepat)* · TAR.BZ2 · 7Z *(password)* · Back ‹ |
| **Files → Fonts** | TTF/OTF *(desktop)* · WOFF *(web)* · WOFF2 *(web, kecil)* · Back ‹ |
| **Cincin ⌥ / Alt** | **Light** · **Balanced** · **Strong** · **Extreme** · 50% · 1080p · 720p · Original |

Cincin hanya berganti saat Anda *masuk* ke sebuah irisan, jadi tidak pernah bolak-balik selama Anda diam.

</details>

<details>
<summary><b>Pintasan keyboard</b></summary>

| Pintasan | Aksi |
|---|---|
| <kbd>⌘ ⇧ K</kbd> / <kbd>Ctrl ⇧ K</kbd> | Tampilkan / sembunyikan flipfile dari mana saja |
| <kbd>⌘ ,</kbd> / <kbd>Ctrl ,</kbd> | Buka / tutup Ring Workshop |
| <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd> | Tempel gambar atau file yang disalin |
| <kbd>⌥ Option</kbd> / <kbd>Alt</kbd> *(tahan saat menyeret)* | Tingkat kompres (dengan ukurannya) dan preset ukuran |
| <kbd>Esc</kbd> | Batalkan tempel, tutup Ring Workshop, atau batalkan Photo Editor |
| <kbd>⌘ Q</kbd> / <kbd>Ctrl Q</kbd> | Keluar |

</details>

<details>
<summary><b>Menempel, hasil, tray, dan ukuran bawaan</b></summary>

**Menempel**: klik lingkaran, tekan <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd>, arahkan ke format, lalu **klik**. Gambar yang disalin disimpan di **Downloads** sebagai `Clipboard 2026-10-20 at 14.03.12.png`; file yang disalin dikonversi di sebelah aslinya, persis seperti saat dijatuhkan. <kbd>Esc</kbd> atau klik di tengah untuk membatalkan.

**Setelah konversi**: klik lingkaran dalam beberapa detik untuk menampilkan hasilnya; tekan dan seret lingkaran untuk memindahkannya ke mana saja. Gelembung di samping lingkaran menjelaskan kegagalan file per file, serta apa yang didapat dan dikorbankan sebuah kompresi.

**Menu bar / tray**

| Item | Fungsinya |
|---|---|
| Show / Hide flipfile | Membawa jendela ke depan, atau menyembunyikannya |
| Keep on Top | Lingkaran tetap di atas jendela lain |
| Show in Dock | *(macOS)* Hapus centang agar flipfile hanya di menu bar, tidak di Dock dan Cmd+Tab |
| Ring Workshop… | Atur cincin, profil ruang kerja, dan di macOS, Ring Look |
| Recent Conversions | 10 hasil terakhir; klik untuk menampilkannya. *Clear History* mengosongkan daftar |
| Undo Last Conversion | Memindahkan hasil terakhir ke **Trash / Recycle Bin**, jadi masih bisa dipulihkan |
| Resize, Quality | Pengaturan bawaan untuk setiap konversi (di bawah) |
| Check for Updates… | Mencari rilis baru sekarang |
| Quit flipfile | Keluar dari aplikasi |

Di macOS ikonnya menyesuaikan menu bar terang dan gelap; di Windows klik kiri untuk tampilkan/sembunyikan dan klik kanan untuk membuka menu; di Linux menu adalah satu-satunya pintu masuk.

**Ukuran dan kualitas bawaan untuk setiap konversi** (menu tray):

| Resize | Quality *(JPG, AVIF, PDF)* |
|---|---|
| Original Size *(bawaan)* | Best (95%) |
| 50% | High (90%) *(bawaan)* |
| Max 3840 px (4K) | Balanced (80%) |
| Max 1920 px (Full HD) | Smaller File (65%) |
| Max 1280 px (HD) | |
| Max 800 px | |

Bila diubah, lingkaran menampilkan lencana kecil seperti `1080p · 80%`. Gambar tidak pernah diperbesar. **Preset ukuran** di cincin ⌥ / Alt mengubah ukuran foto dalam formatnya sendiri bila dijatuhkan langsung, atau arahkan ke salah satunya, lepaskan tombol, lalu jatuhkan ke sebuah format untuk mengubah ukuran *sekaligus* mengonversi.

</details>

<br>

<a id="supported-formats"></a>

## Format yang didukung

Lebih dari **150 format, alat, dan konversi**, semuanya diproses di komputer Anda.

<details open>
<summary><b>📸 Foto & gambar</b></summary>

| Format | Ekstensi | Baca | Tulis | Catatan |
|---|---|:---:|:---:|---|
| **JPEG / JPG** | `.jpg`, `.jpeg` | ✓ | ✓ | Resolusi warna penuh di High/Best; penyetelan MS-SSIM untuk kualitas yang mengutamakan ukuran |
| **PNG** | `.png` | ✓ | ✓ | Lossless; optimasi `oxipng` multi-core saat Compress & Lossless |
| **WebP** | `.webp` | ✓ | ✓ | Lossy (mengikuti Quality) dengan penyetelan untuk tangkapan layar, atau lossless |
| **HEIC / HEIF** | `.heic`, `.heif` | ✓ | ✓ *(macOS)* | Display P3 / sRGB; encoding perangkat keras di macOS |
| **AVIF** | `.avif` | ✓ | ✓ | Kompresi AV1; encoder macOS, rav1e di sistem lain |
| **TIFF** | `.tiff`, `.tif` | ✓ | ✓ | Deflate lossless saat Compress |
| **BMP** | `.bmp` | ✓ | ✓ | 24-bit bila tidak ada alpha |
| **GIF** | `.gif` | ✓ | ✓ | Satu frame; beberapa foto → GIF animasi |
| **Windows ICO** | `.ico` | ✓ | ✓ | 16–256 px dalam satu ikon |
| **Apple ICNS** | `.icns` | — | ✓ | Irisan retina 16–1024 px |
| **SVG** | `.svg` | — | ✓ | SVG yang membungkus data PNG lossless |
| **TGA** | `.tga` | ✓ | ✓ | Tekstur game & VFX, 24/32-bit |
| **OpenEXR** | `.exr` | ✓ | ✓ | HDR float 32-bit |
| **Radiance HDR** | `.hdr` | ✓ | ✓ | HDR RGBE |
| **QOI** | `.qoi` | ✓ | ✓ | Lossless yang cepat |
| **JPEG XL** | `.jxl` | ✓ | ✓ | Baca lossy dan lossless di semua sistem; tulis lossless |
| **Netpbm PPM** | `.ppm` | ✓ | ✓ | Portable Pixmap |
| **Photoshop PSD** | `.psd` | ✓ *(codec OS)* | — | Gambar yang diratakan |
| **JPEG 2000** | `.jp2`, `.j2k` | ✓ *(codec OS)* | — | |
| **Camera RAW** | `.dng`, `.cr2`, `.cr3`, `.nef`, `.arw`, `.orf`, `.rw2`, `.raf` | ✓ *(codec OS)* | — | Canon, Nikon, Sony, Apple, Fuji, Olympus, Panasonic |

</details>

<details>
<summary><b>✨ Alat foto</b></summary>

| Alat | Irisan | Fungsinya |
|---|---|---|
| **Tingkat kompres** | Cincin ⌥ / Alt | Light · Balanced · Strong · Extreme, dengan ukuran ditampilkan sebelum dijatuhkan |
| **Kompres ke ukuran target** | `1 MB` · `500 KB` · `200 KB` · `100 KB` | Pasti di bawah ukuran itu, dengan menurunkan kualitas lalu resolusi bila perlu |
| **Lossless / Auto** | `Lossless` · `Auto` | `oxipng` / WebP lossless / Deflate tanpa mengubah satu piksel pun, atau file lebih kecil secara otomatis |
| **AI Upscale** | `Upscale ›` `Photo` · `Text` · `Plain` (2× / 4×) | Photo: tekstur dan wajah, warnanya sendiri sedikit lebih segar; Text: tulisan dibaca dan diketik ulang dengan tajam; Plain: hanya diperbesar. Format sama, hingga 200 MP |
| **AI Colorize** | `Colorize` | Foto hitam-putih atau sepia diberi warna (DDColor), ukuran dan format sama |
| **Hapus latar** | `Remove BG` *(macOS 14+)* | Objek di atas PNG transparan lewat macOS Vision |
| **Transformasi** | `Rotate` · `Flip` · `B&W` | Putar 90°/180°, balik, skala abu-abu, dalam format file itu sendiri |
| **Square 1:1** | `Square 1:1` | Menambah ruang menjadi persegi tanpa memotong (latar putih untuk JPG/BMP, transparan untuk lainnya) |
| **GIF animasi** | `GIF anim` | Beberapa foto → satu GIF yang berulang |
| **Slides** | `Slides` | Satu foto → satu slide 16:9; beberapa → satu presentasi |
| **Bersihkan metadata** | `Clean EXIF` | Menghapus EXIF, GPS, XMP, IPTC, dan komentar; lossless untuk JPG dan PNG, profil warna dipertahankan |

</details>

<details>
<summary><b>📄 Dokumen & Office</b></summary>

| Format | Ekstensi | Baca | Tulis | Catatan |
|---|---|:---:|:---:|---|
| **PDF** | `.pdf` | ✓ | ✓ | Typst & PDFium bawaan; → Word yang bisa diedit, slide, atau gambar (200 dpi); beberapa PDF dan foto → satu PDF gabungan |
| **Word** | `.docx` | ✓ | ✓ | Tata letak, tabel, gaya, gambar; → PDF, PPTX, MD, TXT, HTML, RTF, EPUB, ODT |
| **WORD OCR** | pindaian & foto → `.docx` | ✓ | ✓ | macOS Vision / Windows OCR, pindaian dipertahankan sebagai latar |
| **Word lama** | `.doc`, `.dot` | ✓ | — | Lewat Word atau LibreOffice bila terpasang |
| **PowerPoint** | `.pptx`, `.ppsx`, `.pptm`, `.potx` | ✓ | ✓ | → PDF, gambar, handout Word, kerangka; apa pun → slide |
| **PowerPoint lama** | `.ppt`, `.pps`, `.pot`, `.odp` | ✓ | — | Lewat PowerPoint atau LibreOffice (kerangka `.odp` bawaan) |
| **Markdown / TXT / HTML / RTF / EPUB / ODT** | `.md`, `.txt`, `.html`, `.rtf`, `.epub`, `.odt` | ✓ | ✓ | Ke arah mana pun, dan → Word, PDF, slide |
| **AI Summary** *(macOS)* | dokumen, pindaian, rekaman apa pun | ✓ | `.md` | Apple Intelligence di Mac ini |

</details>

<details>
<summary><b>📊 Spreadsheet & data</b></summary>

| Format | Ekstensi | Baca | Tulis | Catatan |
|---|---|:---:|:---:|---|
| **Excel** | `.xlsx`, `.xlsm` | ✓ | ✓ | Mencetak setiap sheet ke PDF dengan format angka Excel |
| **Excel & Calc lama** | `.xls`, `.xlt`, `.ods` | ✓ | — | Lewat Excel atau LibreOffice |
| **CSV / TSV** | `.csv`, `.tsv`, `.tab` | ✓ | ✓ | Pemisah dikenali otomatis; angka nol di depan dipertahankan |
| **JSON / YAML / XML** | `.json`, `.yaml`, `.yml`, `.xml` | ✓ | ✓ | Record ⇄ tabel |
| **SQL** | `.sql` | — | ✓ | `CREATE TABLE` + `INSERT INTO` dari tabel apa pun |
| **Tabel Markdown** | `.md` | ✓ | ✓ | Gaya GitHub |

</details>

<details>
<summary><b>🎬 Video, 🎵 audio & 🎙️ ucapan</b></summary>

| Format / alat | Baca | Tulis | Catatan |
|---|:---:|:---:|---|
| **MP4** (H.264 + AAC), **MOV**, **WEBM** (VP9 + Opus), **MKV**, **AVI**, **FLV** | ✓ | ✓ | |
| **Klip GIF** | ✓ | ✓ | 12 fps, diskalakan dengan Lanczos |
| **Compress** (tingkat atau Video → Tools), **Mute**, **Ambil audio**, **1080p**, **720p** | ✓ | ✓ | Mute dan Compress bawaan di macOS dan Windows |
| **MP3**, **WAV**, **M4A (AAC)**, **FLAC**, **OGG**, **AIFF**, **OPUS**, **AAC**, **CAF**, **ALAC**, **WMA** | ✓ | ✓ | Jatuhkan video untuk mengambil suaranya |
| **Subtitle / transkrip** | rekaman & video | SRT · VTT · ASS · LRC · SBV · TXT · DOCX · MD | Whisper `small`, 99 bahasa |
| **File subtitle** | SRT · VTT · ASS/SSA · LRC · SBV | SRT · VTT · ASS · LRC · SBV · TXT · DOCX · MD | Dikonversi, bukan ditranskripsi |

*`ffmpeg` dipakai bila terpasang (semua format dan alat). Tanpa itu: macOS menangani WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF, MP4, MOV, Mute, 1080p, 720p, dan Compress; Windows menangani MP4, Mute, 1080p, 720p, dan Compress; Linux perlu `ffmpeg` untuk video dan audio. Subtitle dan transkrip membaca suaranya sendiri di semua sistem.*

</details>

<details>
<summary><b>🗂️ Arsip</b></summary>

| Format | Ekstensi | Baca | Tulis | Catatan |
|---|---|:---:|:---:|---|
| **ZIP** | `.zip`, `.zipx` | ✓ | ✓ | Deflate di semua core; membaca Deflate64, BZip2, LZMA, XZ, Zstandard, PPMd |
| **7-Zip** | `.7z` | ✓ | ✓ | LZMA2, solid, di semua core; membaca LZMA, BZip2, Deflate, PPMd, Zstandard |
| **TAR** | `.tar` | ✓ | ✓ | GNU dan POSIX, nama panjang, tautan |
| **TAR.GZ / .XZ / .ZST / .BZ2 / .LZ** | `.tar.gz`, `.tgz`, `.tar.xz`, `.txz`, `.tar.zst`, `.tar.bz2`, `.tar.lz` | ✓ | ✓ *(kecuali LZ)* | XZ dan Zstandard di semua core |
| **File terkompres tunggal** | `.gz`, `.xz`, `.zst`, `.bz2`, `.lz` | ✓ | — | `server.log.gz` → `server.log` |
| **RAR, ISO, CAB, XAR, CPIO, DEB, .Z** | `.rar`, `.iso`, `.cab`, … | ✓ | — | Lewat pengarsip bawaan sistem (bsdtar); RAR di macOS dan Windows 11 |
| **Font** | `.ttf`, `.otf`, `.woff`, `.woff2` | ✓ | ✓ | WOFF2 dengan transformasi glyf; tabel dipertahankan apa adanya |

</details>

<details>
<summary><b>Tempat hasil disimpan</b></summary>

flipfile **tidak pernah menimpa** file. Bila sebuah nama sudah dipakai, ditambahkan `_2`, `_3`, ….

| Aksi | Hasil |
|---|---|
| Konversi `photo.png` ke JPG | `photo_converted.jpg` (di sebelah file asli) |
| Beberapa gambar atau PDF → PDF / beberapa gambar → PowerPoint | `firstfile_merged.pdf` / `firstimage_merged.pptx` |
| Word / Excel / PowerPoint → PDF | `report_converted.pdf` |
| PDF → Word | `report_converted.docx` |
| PDF atau Word multi-halaman → PNG | folder `document_pages/` berisi `page-01.png`, … |
| Tingkat kompres, ukuran target, lossless | `photo_compressed.jpg` · `photo_200kb.jpg` · `photo_lossless.png` |
| AI upscale | `photo_2x.jpg` / `photo_4x.jpg` |
| Hapus latar / bersihkan metadata | `photo_nobg.png` / `photo_clean.jpg` |
| Putar / balik / skala abu-abu / persegi | `photo_rotated.jpg` · `photo_flipped.jpg` · `photo_grayscale.jpg` · `photo_square.jpg` |
| Beberapa gambar → GIF animasi | `firstimage_animated.gif` |
| Video → GIF / Mute / 1080p | `clip_animated.gif` · `clip_muted.mp4` · `clip_1080p.mp4` |
| Transcribe → SRT / VTT / TXT / Word / MD | `clip.srt` · `clip.vtt` · `clip_transcript.txt` · `clip_transcript.docx` · `clip_transcript.md` |
| AI Summary | `report_summary.md` |
| Files → ZIP / 7Z / TAR.GZ | `Photos.zip` (sebuah folder) · `report.zip` (sebuah file) · `Archive.zip` (beberapa) |
| Extract | file atau folder di dalam arsip, atau folder dengan nama arsipnya |
| PDF → Split / Rotate / Images / Unlock | folder `report_pages/` · `report_rotated.pdf` · folder `report_images/` · `report_unlocked.pdf` |
| Font → WOFF2 / WOFF / TTF | `Brand.woff2` · `Brand.woff` · `Brand.ttf` (nama sama, di sebelahnya) |
| File subtitle → format lain | `film.vtt` · `film.ass` · `film.lrc` · `film_transcript.txt` |
| Gambar yang ditempel dari clipboard | `~/Downloads/Clipboard 2026-10-20 at 14.03.12.png` |

</details>

<details>
<summary><b>Catatan per platform</b></summary>

| | macOS | Windows | Linux |
|---|---|---|---|
| Input HEIC / AVIF | Bawaan (ImageIO) | **HEIF Image Extensions** gratis (dan **AV1 Video Extension** untuk AVIF) dari Microsoft Store; flipfile memberi tahu bila belum ada | Belum didukung |
| Output HEIC | ✓ | — | — |
| Cincin kompres ⌥ / Alt | ✓ | ✓ | Preset di menu tray |
| Video tanpa `ffmpeg` | MP4, MOV, Mute, 1080p, 720p, Compress | MP4, Mute, 1080p, 720p, Compress | Perlu `ffmpeg` |
| Audio tanpa `ffmpeg` | WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF | Hanya tingkat kompres | Perlu `ffmpeg` |
| Remove BG | macOS 14+ | — | — |
| WORD OCR | Vision | Windows.Media.Ocr | — |
| AI Summary | macOS 26 + Apple Intelligence | — | — |
| AI Upscale | Neural Engine + GPU | GPU DirectX 12 (DirectML) | CPU |
| Pengetikan ulang Upscale Text | Vision OCR | Windows.Media.Ocr | — (diperbesar dengan setia) |
| Transcribe | GPU di Apple silicon | CPU | CPU (AVX2) |
| Efek kaca | Liquid Glass bawaan (macOS 26+), blur sebelumnya | Hampir solid (CSS) | Hampir solid (CSS) |

</details>

<br>

<a id="privacy--security"></a>

## Privasi & keamanan

flipfile bekerja **offline**: file tidak pernah meninggalkan komputer Anda, tidak ada akun dan tidak ada telemetri. Satu-satunya permintaan jaringan otomatis adalah pemeriksaan pembaruan, yang membaca `latest.json` dari GitHub Releases repositori ini dan tidak mengirim apa pun tentang Anda atau file Anda; pembaruan hanya dipasang bila membawa tanda tangan pengelola. Selain itu, hanya model terjemahan untuk Translate yang diunduh dari Hugging Face, jika Anda memintanya di Ring Workshop. Ringkasan AI ditulis oleh model **di perangkat** milik Apple Intelligence, dan transkripsi serta upscaling berjalan dengan model yang dibundel, jadi tidak ada yang diunggah di sana juga.

<details>
<summary><b>Data yang disimpan, secara rinci</b></summary>

Dua file kecil di folder data aplikasi:

| File | Isi |
|---|---|
| `history.json` | Lokasi 50 konversi terakhir Anda (untuk *Recent Conversions* dan *Undo*) |
| `settings.json` | Pilihan Resize dan Quality Anda, Keep on Top, dan Show in Dock |

| OS | Folder data aplikasi |
|---|---|
| macOS | `~/Library/Application Support/com.satria.flipfile/` |
| Windows | `%APPDATA%\com.satria.flipfile\` |
| Linux | `~/.local/share/com.satria.flipfile/` |

Tata letak Ring Workshop, profil ruang kerja, dan Ring Look Anda disimpan di penyimpanan jendela aplikasi itu sendiri (`localStorage`) di komputer Anda. Gambar yang ditempel dari clipboard ditulis dulu ke folder cache aplikasi; salinan itu diganti pada tempelan berikutnya dan dihapus setiap kali aplikasi dibuka. *Clear History* di menu tray mengosongkan `history.json`. File yang diseret di atas jendela mungkin dibaca untuk memperkirakan ukuran hasil kompres, tetapi tidak pernah dikonversi atau ditulisi sebelum Anda menjatuhkannya.

</details>

<details>
<summary><b>Keamanan, lapis demi lapis</b></summary>

flipfile membuka file dari mana saja, jadi dirancang tetap aman meski ada yang salah di salah satu lapisannya.

| Lapisan | Perlindungan |
|---|---|
| **Content Security Policy** (`tauri.conf.json`) | Antarmuka hanya boleh menjalankan file skrip, gaya, dan font milik aplikasi sendiri. Tanpa `eval`, tanpa skrip atau event handler inline, tanpa gambar, frame, atau permintaan jaringan jarak jauh. `default-src 'none'`. |
| **CSP server dev** (`vite.config.ts`) | `tauri dev` mendapat kebijakan yang sama dari server dev Vite (kecuali skrip/gaya inline, yang dibutuhkan hot reload). |
| **Prototipe dibekukan** | `freezePrototype` memblokir serangan prototype pollution di webview. |
| **Hak akses seminimal mungkin** (`capabilities/`) | Antarmuka hanya bisa mendengarkan event, membaca faktor skala, memindahkan jendela, menampilkan file, dan memanggil perintah milik flipfile sendiri. Panel ringkasan dan gelembung notifikasi hanya bisa mengerjakan tugasnya masing-masing. Selebihnya ditolak. |
| **Perintah aplikasi di bawah ACL** (`build.rs`) | Perintah milik flipfile dideklarasikan di sebuah `AppManifest`, sehingga capabilities berlaku untuknya seperti untuk perintah plugin. |
| **Hanya file yang diizinkan pengguna** (`src-tauri/src/state/grants.rs`) | Backend hanya mengonversi file yang benar-benar dijatuhkan atau ditempel pengguna, dicatat dari event native sebelum antarmuka melihatnya. Folder hasil ditentukan di Rust, tidak pernah oleh antarmuka. |
| **Pemeriksaan input** | Nama gambar yang ditempel dibersihkan; nilai geometri jendela diperiksa rentangnya. |
| **Decoding yang aman memori** | Gambar di-decode di Rust; HEIC/AVIF oleh sistem operasi; PDF oleh PDFium, dikunci ke rilis yang diketahui. |
| **Unduhan yang dikunci** (`scripts/fetch-*.mjs`) | PDFium, model AI, dan ONNX Runtime dikunci dengan SHA-256 dan diperiksa ulang setiap build; ketidakcocokan apa pun menghentikan build. |
| **Aplikasi Office dijalankan dengan aman** (`src-tauri/src/office/apps.rs`) | Lokasi file diberikan sebagai argumen, tidak pernah disisipkan ke teks skrip; setiap proses punya batas waktu; LibreOffice mendapat profil pribadi sementara. Dokumen Word dibaca dengan batas ukuran (tanpa zip bomb), tautan eksternal tidak pernah diikuti, dan teks di-escape sebelum ditata. |
| **AI di prosesnya sendiri** (`src-tauri/intelligence/main.swift`) | Apple Intelligence berjalan di helper kecil, `flipfile-ai`, yang hanya mendapat teks dokumen dan tidak lebih. Model yang macet atau crash tidak bisa ikut menjatuhkan aplikasi. |
| **Offline** | Tanpa telemetri dan tanpa konten jarak jauh; webview hanya bisa berbicara dengan aplikasi itu sendiri. |

Unduh flipfile **hanya dari GitHub Releases repositori ini** (atau tap Homebrew dan Winget, yang mengarah ke sana). Untuk melaporkan kerentanan, mohon jangan membuka issue publik; lihat [SECURITY.md](SECURITY.md).

</details>

<br>

<a id="faq"></a>

## FAQ

<details>
<summary><b>Apakah flipfile benar-benar gratis?</b></summary>

Ya. flipfile open source dengan lisensi MIT: tanpa masa uji coba, tanpa versi Pro, tanpa watermark, tanpa akun.

</details>

<details>
<summary><b>Apakah file saya diunggah ke suatu tempat?</b></summary>

Tidak. Setiap konversi, kompresi, upscale, transkripsi, dan ringkasan berjalan di komputer Anda. Matikan Wi-Fi dan semuanya tetap jalan. Satu-satunya permintaan otomatis yang dibuatnya adalah pemeriksaan pembaruan ke GitHub Releases. Model terjemahan hanya diunduh dari Hugging Face jika Anda memintanya di Ring Workshop.

</details>

<details>
<summary><b>Kenapa unduhannya sekitar 600 MB?</b></summary>

flipfile membawa model AI-nya sendiri agar tidak ada yang perlu diunduh belakangan atau dikirim ke server: sekitar 190 MB untuk Whisper (transkripsi), sekitar 140 MB untuk upscaling dan pemulihan wajah, dan sekitar 300 MB untuk Upscale Photo, Upscale Text (dengan font terbuka yang dipakainya untuk mengetik) dan Colorize, ditambah PDFium dan mesin tata letak Typst untuk dokumen Office. Di Windows dan Linux juga dibundel ONNX Runtime.

</details>

<details>
<summary><b>Apakah saya perlu Microsoft Office, LibreOffice, atau ffmpeg?</b></summary>

Tidak untuk dokumen: flipfile punya mesin sendiri untuk Word, Excel, dan PowerPoint (file lama `.doc`/`.xls`/`.ppt` butuh Office atau LibreOffice). Untuk video dan audio tergantung sistemnya: macOS menangani format umum sendiri, Windows menangani MP4, Mute, 1080p, 720p, dan Compress, dan Linux perlu `ffmpeg` (`sudo apt install ffmpeg`). Memasang `ffmpeg` membuka semua format dan alat di mana saja. Transcribe tidak pernah membutuhkannya untuk format yang umum.

</details>

<details>
<summary><b>Kenapa Mac atau PC saya memberi peringatan saat pertama kali?</b></summary>

flipfile belum ditandatangani dengan Apple Developer ID berbayar atau sertifikat code-signing Windows, jadi Gatekeeper dan SmartScreen tidak mengenali penerbitnya. Tidak ada yang menandainya berbahaya; lihat [Pembukaan pertama](#download) untuk klik sekali itu, dan [Verifikasi unduhan Anda](#download) untuk memeriksa filenya sendiri.

</details>

<details>
<summary><b>Fitur mana yang butuh Mac?</b></summary>

AI Summary butuh Mac dengan Apple Intelligence (macOS 26, Apple silicon); Remove BG butuh macOS 14+; output HEIC hanya di macOS. WORD OCR berjalan di macOS dan Windows. Selebihnya, termasuk Transcribe, AI Upscale, dan tingkat kompres, juga berjalan di Windows. Di Linux, dokumen, foto, Transcribe, dan AI Upscale langsung berfungsi; video dan audio perlu `ffmpeg`, dan cincin ⌥ / Alt belum ada (gunakan Resize / Quality di menu tray).

</details>

<details>
<summary><b>Bagaimana cara memperbarui?</b></summary>

flipfile memeriksa pembaruan beberapa detik setelah dibuka; bila ada, klik **Update Now** di dialognya. Anda juga bisa memilih **Check for Updates…** di menu tray, atau menjalankan `brew upgrade --cask flipfile` / `winget upgrade wcksnrdn.flipfile`. Salinan yang dipasang dari Microsoft Store diperbarui oleh Store.

</details>

<details>
<summary><b>Ada yang gagal dikonversi. Lalu bagaimana?</b></summary>

Gelembung di samping lingkaran memberi tahu apa yang gagal dan kenapa, file per file. Solusi umum ada di [Troubleshooting](README.md#for-developers) (bahasa Inggris); selain itu silakan [buka issue](https://github.com/wcksnrdn/flipfile/issues) dengan jenis file dan OS Anda.

</details>

<br>

## Untuk pengembang

Cara menjalankan, membangun, dan menguji flipfile, struktur proyek, cara kerjanya, detail mesin Office, dan troubleshooting ada di [README bahasa Inggris](README.md#for-developers). Laporan bug, ide, dan pull request dipersilakan; baca [CONTRIBUTING.md](CONTRIBUTING.md) dulu.

<br>

## Terima kasih

flipfile berdiri di atas karya open source yang hebat: [Tauri](https://tauri.app), [Typst](https://typst.app), [PDFium](https://pdfium.googlesource.com/pdfium/) (lewat [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries)), [whisper.cpp](https://github.com/ggml-org/whisper.cpp) dan [Whisper](https://github.com/openai/whisper) dari OpenAI, [Silero VAD](https://github.com/snakers4/silero-vad), [Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN), [RestoreFormer++](https://github.com/wzhouxiff/RestoreFormerPlusPlus), [4xFaceUpSharpLDAT](https://github.com/Phhofm/models), [YuNet](https://github.com/opencv/opencv_zoo), [ONNX Runtime](https://onnxruntime.ai), [Symphonia](https://github.com/pdeljanov/Symphonia), [lopdf](https://github.com/J-F-Liu/lopdf), [oxipng](https://github.com/shssoichiro/oxipng), [rav1e](https://github.com/xiph/rav1e), [4xNomos8kSC](https://github.com/Phhofm/models/releases/tag/4xNomos8kSC), [FBCNN](https://github.com/jiaxi-jiang/FBCNN), [DDColor](https://github.com/piddnad/DDColor), [zip](https://github.com/zip-rs/zip2), [sevenz-rust2](https://github.com/hasenbanck/sevenz-rust2), [jxl-oxide](https://github.com/tirr-c/jxl-oxide), dan [ttf-parser](https://github.com/harfbuzz/ttf-parser). Lisensi model tercantum di [`src-tauri/models/LICENSES.md`](src-tauri/models/LICENSES.md).

<br>

<div align="center">

<img src="src-tauri/icons/128x128.png" width="64" alt="">

**flipfile** &nbsp;·&nbsp; Drop. Flip. Done.

[**Unduh gratis**](https://github.com/wcksnrdn/flipfile/releases/latest) &nbsp;·&nbsp; [flipfile.satria.cloud](https://flipfile.satria.cloud)

<sub>[MIT](LICENSE) © wcksnrdn</sub>

<sub>Perangkat lunak ini sebagian didasarkan pada karya Independent JPEG Group.</sub>

</div>
