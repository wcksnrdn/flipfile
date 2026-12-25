<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="120" alt="flipfile のアイコン">

# flipfile

### ファイルをドロップ。形式を指す。完了。

**デスクトップにガラスの円がひとつだけ。それがファイル変換ツールです。**<br>
写真、PDF、Word、Excel、PowerPoint、データ、動画、音声、スキャン、録音を<br>
**あなたのパソコンの中だけで**変換・圧縮・高画質化・文字起こし。<br>
アップロードなし。アカウントなし。待ち時間なし。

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

<img src="docs/media/hero.webp" width="100%" alt="flipfile のイントロ：HEIC 写真のカードがガラスの円に落ちて JPG に裏返り、どんどん速く裏返り続け、裏返るたびにカードが 1 枚残り、すべての形式とツールのカードが壁になって、カウンターが 150 を超えます。波が壁を裏返すと、カードの裏面が flipfile のロゴと名前になり、No uploads、No account、Free & open source が並びます。最後にカードは最初の 1 枚に折りたたまれます">

<br>

[English](README.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · **日本語** · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Bahasa Indonesia](README.id.md) · [Bahasa Melayu](README.ms.md)

[**ダウンロード**](#download) &nbsp;·&nbsp; [新機能](#whats-new) &nbsp;·&nbsp; [機能](#features) &nbsp;·&nbsp; [使い方](#how-to-use) &nbsp;·&nbsp; [対応形式](#supported-formats) &nbsp;·&nbsp; [プライバシー](#privacy--security) &nbsp;·&nbsp; [よくある質問](#faq) &nbsp;·&nbsp; [ウェブサイト](https://flipfile.satria.cloud)

</div>

> [!NOTE]
> これは[英語の README](README.md) の翻訳で、最新版より遅れている場合があります。ボタン、メニュー、リングのスライスの名前は、アプリの表示どおり英語のままにしています。

<br>

<a id="whats-new"></a>

## 0.16 の新機能

> [!TIP]
> **検索できる PDF。** スキャンした PDF や書類の写真を **Searchable**（Office → PDF Tools、macOS と Windows）にドロップすると、見た目はそのままで、文字を検索・選択・コピーできるようになります。

- **PDF ツールが増えました**：全ページに **Numbers**（ページ番号）、好きな文字の **Watermark**、そして円の横のカードでページの並べ替え・回転・削除ができる **Pages**。結合した PDF は入力可能なフォームとしおりを保ちます。[詳しく ↓](#office-word-excel-powerpoint)
- **Liquid glass** *（macOS）*：円が透明なガラスになり、Ring Workshop の背後にも本物のガラスが入りました。
- **Ring Look** *（macOS）*：Ring Workshop のカラーテーマ（Midnight、Ocean、Violet、Rose、Sunset、Forest、または好きな色）に加え、スライスのすりガラスの強さと Workshop の暗さも調整できます。
- **Show in Dock** *（macOS）*：メニューバーのメニューでチェックを外すと、flipfile はメニューバーだけに常駐します。[@beckermattan](https://github.com/beckermattan) さんのリクエストです。

詳細は [CHANGELOG](CHANGELOG.md)（英語）をご覧ください。

<br>

## flipfile を選ぶ理由

<table>
<tr>
<td width="33%" valign="top">

### 🔒 プライバシー第一
すべての変換はあなたのパソコンの中で行われます。ファイルが外に出ることはなく、アカウントもテレメトリもありません。Wi-Fi をオフにしても動きます。

</td>
<td width="33%" valign="top">

### ⚡ すぐに完了
アップロードも順番待ちも、「ダウンロードは 30 秒後に始まります」もありません。円にドラッグして、形式を指して、離すだけ。結果は元のファイルの隣に保存されます。

</td>
<td width="33%" valign="top">

### 🧰 何でもこなす
150 以上の形式とツール：iPhone の HEIC、PDF ⇄ Word、Excel と PowerPoint → PDF、データ形式、動画、音声、OCR、圧縮、高画質化、背景の削除、字幕、文字起こし。

</td>
</tr>
<tr>
<td width="33%" valign="top">

### ✦ AI はあなたのパソコンで
**Transcribe**（Whisper）、**AI Upscale**（Real-ESRGAN ベース＋顔の復元）、**AI Summary**（Apple Intelligence）はすべてローカルで動きます。クレジット不要、クラウド不要、透かしもなし。

</td>
<td width="33%" valign="top">

### 🖨️ Office らしさそのまま
Word、Excel、PowerPoint を元の見た目どおりの PDF に。**何もインストール不要**です。flipfile は独自の組版エンジンを持ち、Office や LibreOffice があればそれも使います。

</td>
<td width="33%" valign="top">

### 💸 無料・オープンソース
MIT ライセンス。GitHub Actions で公開ビルドされ、すべてのインストーラーにチェックサムと署名付きのビルド来歴が付きます。Mac、Windows、Linux に対応。

</td>
</tr>
</table>

<details>
<summary><b>flipfile とオンライン変換サービスの比較</b></summary>

| | **flipfile** | 一般的なオンライン変換サービス |
|---|---|---|
| ファイルの行き先 | どこにも行かない：あなたのパソコンで変換 | 他人のサーバーにアップロード |
| アカウント登録 | 不要 | 大きなファイルでは必要なことが多い |
| 無料時間・サイズ・1 日の回数の制限 | なし | よくある |
| 順番待ち | なし | 無料プランではよくある |
| 透かしと広告 | なし | よくある |
| オフラインで使える | はい | いいえ |
| 価格 | 無料（MIT） | 無料枠のあとはサブスクリプション |

</details>

<br>

## 実際の動き

<table>
<tr>
<td width="50%" valign="top">

**ドラッグして、指して、離す**<br>
<sub>形式に向かって動かすとスライスが光ります。離せば完了。結果は元のファイルの隣に。</sub>

<img src="docs/media/drag.webp" width="100%" alt="HEIC 写真を flipfile にドラッグして JPG の上で離す">

</td>
<td width="50%" valign="top">

**圧縮後のサイズを先に確認**<br>
<sub>ドラッグ中に ⌥ Option / Alt を押したまま：レベルを選ぶと、離す前に仕上がりのサイズがわかります。</sub>

<img src="docs/media/compress.webp" width="100%" alt="Option を押すと圧縮リングが表示され、写真が 85% 小さくなる">

</td>
</tr>
<tr>
<td width="50%" valign="top">

**まとめて一括処理**<br>
<sub>写真を 10 枚選んでまとめてドロップ。1 枚ずつ仕上がっていきます。</sub>

<img src="docs/media/batch.webp" width="100%" alt="10 枚の写真が一度に WEBP に変換され、それぞれにチェックマークが付く">

</td>
<td width="50%" valign="top">

**編集できる PDF → Word**<br>
<sub>表、段組み、ヘッダー、画像を画像として貼り付けるのではなく、組み直します。</sub>

<img src="docs/media/pdf.webp" width="100%" alt="Word に変換して開いた PDF。表と 2 段組みが強調表示されている">

</td>
</tr>
<tr>
<td width="50%" valign="top">

**スキャンや写真 → テキスト**<br>
<sub>WORD OCR がレシートやスキャンしたページを、パソコン自身の文字認識で読み取ります。</sub>

<img src="docs/media/ocr.webp" width="100%" alt="レシートの写真が編集できる Word 文書になる">

</td>
<td width="50%" valign="top">

**オフラインで動く**<br>
<sub>Wi-Fi をオフにしても変換できます。何もアップロードしないからです。</sub>

<img src="docs/media/offline.webp" width="100%" alt="メニューバーから Wi-Fi をオフにする">

</td>
</tr>
</table>

<br>

<a id="features"></a>

## 機能

| | 機能 | できること | 対応 OS |
|---|---|---|---|
| 🗜️ | [**圧縮レベル**](#compress-levels) | 写真、PDF、Word/Excel/PowerPoint、OpenDocument、EPUB、GIF、動画、録音を 4 段階で圧縮。ドロップ前にサイズを表示 | macOS · Windows *（Linux：トレイのプリセット）* |
| 🎙️ | [**Transcribe**](#transcribe) | 録音や動画 → SRT/VTT/ASS 字幕、LRC 同期歌詞、TXT・Word・Markdown の文字起こし。99 言語。字幕ファイルの形式変換も | macOS · Windows · Linux |
| 🗂️ | [**アーカイブ**](#archives) | ファイルやフォルダー → ZIP、7Z、TAR.GZ、TAR.XZ、TAR.ZST、TAR.BZ2。ZIP、7Z、RAR、TAR、GZ、ISO などを展開。アーカイブ形式どうしの変換 | macOS · Windows · Linux |
| 🔤 | [**フォント**](#fonts) | TTF/OTF ⇄ WOFF ⇄ WOFF2。すべてのテーブルを保持 | macOS · Windows · Linux |
| 🔍 | [**AI Upscale**](#ai-upscale) | 写真を 2 倍・4 倍に。本物の質感と HD の顔、色はそのまま。書類やスクリーンショットは文字をくっきり打ち直し。白黒写真のカラー化 | macOS · Windows · Linux |
| ✦ | [**AI Summary**](#ai-summary) | どんな書類や録音も解説：見出し、要点、数字、ToDo。質問もできます | Apple Intelligence 搭載の macOS 26 |
| 📄 | [**Office**](#office-word-excel-powerpoint) | Word ⇄ PDF、Excel → PDF、PowerPoint ⇄ PDF/Word/画像、何でも → スライド | macOS · Windows · Linux |
| 🔤 | [**WORD OCR**](#office-word-excel-powerpoint) | 書類のスキャンや写真 → 編集できる Word | macOS · Windows |
| 🎨 | [**Photo Editor**](#photo-editor) | 円の横で写真の調整、ルック、切り抜き、回転、反転、サイズ変更。フル解像度で保存 | macOS · Windows · Linux |
| 🖼️ | [**写真**](#photos) | HEIC、AVIF、JPEG XL、EXR、RAW を含む 20 の画像形式。背景の削除、変形、正方形、GIF、ICO/ICNS | macOS · Windows · Linux |
| 🎬 | [**動画と音声**](#video--audio) | MP4、MOV、WEBM、MKV、AVI、FLV、GIF クリップ。消音、音声の抽出、1080p/720p。11 の音声形式 | macOS · Windows · Linux *（一部は `ffmpeg` が必要）* |
| 🧩 | [**Ring Workshop**](#make-it-yours) | リングの並べ替え、自作、ワークスペースのプロファイル切り替え | macOS · Windows · Linux |

<a id="compress-levels"></a>

### 圧縮レベル

ドラッグ中に <kbd>⌥ Option</kbd>（macOS）または <kbd>Alt</kbd>（Windows）を押したままにします。リングに 4 つの圧縮レベル **Light · Balanced · Strong · Extreme** と、サイズのプリセット **50% · 1080p · 720p · Original** が並びます。レベルを指すと、**ドロップする前に**円が結果を教えてくれます。たとえば `4.2 MB → 610 KB` や `−85% · Fine detail softens · max 1920 px` のように。各レベルのスライスにも予想サイズが表示されます。これらのレベルは **Ring Workshop**（カテゴリー *Compress*）で好きなリングに置くこともでき、その場合もキーを押さずに同じようにサイズが表示されます。

| レベル | 写真 | PDF *（中の画像。文字はくっきり、選択可能なまま）* | Word、Excel、PowerPoint、OpenDocument *（中の画像を表示サイズに合わせて）* | EPUB | アニメーション GIF | 動画（MP4） | 録音（M4A） |
|---|---|---|---|---|---|---|---|
| **Light** | 見た目は同じ | 画像を 200 dpi に | 画像を 200 dpi に | 画像を最大 2400 px | 全フレーム、色も正確 | 見た目は同じ、最大 1080p | 160 kbps |
| **Balanced** | ほぼ見分けがつかない | 画像を 150 dpi に | 画像を 150 dpi に | 画像を最大 1800 px | 色数を減らす | 少しやわらかく、最大 1080p | 128 kbps |
| **Strong** | 細部がやわらかくなる、最大 1920 px | 画像を 110 dpi に | 画像を 110 dpi に | 画像を最大 1400 px | 最大 480 px | やわらかく、720p | 96 kbps |
| **Extreme** | 目に見えてやわらかい、最大 1280 px | 画像を 72 dpi に | 画像を 72 dpi に | 画像を最大 1000 px | フレーム半分、最大 320 px | 動きでブロックが出る、480p | 48 kbps モノラル |

- **書類は書類のまま**：`.docx` は `.docx` として戻り、文字、スタイル、数式、グラフ、マクロ、レイアウトはそのままです。Word の *Compress Pictures* と同じく、各画像は文書内の表示サイズ（トリミングも含む）に合わせてそのレベルの解像度に縮小されます。PNG として貼られた写真は Balanced 以上で JPEG になり（スクリーンショットと透過画像は PNG のまま）、プレゼンテーション内の動画と録音にはそのレベルのビットレートが使われます。DOCX、XLSX、PPTX（マクロ付きやテンプレートも含む）、ODT、ODS、ODP、ODG、EPUB に対応。署名付きの文書は、変更すると署名が壊れるため手を加えません。古い `.doc`、`.xls`、`.ppt` は先に新しい形式で保存してください。
- **GIF はアニメーションのまま**：各フレームは変化した部分だけを保存し、小さくなる場合は共通のパレットを使います。
- **Camera RAW、PSD、JPEG 2000** は、macOS と Windows ではどのレベルでも JPG になります（`CR2 → JPG`）。
- **推測ではなく実測**：写真、PDF、書類、GIF はメモリ上で実際に圧縮してサイズを求めます。動画と録音（プレゼンテーション内のものも）は長さから計算します（`≈`、Mac の動画で誤差は約 5% 以内）。
- **元より大きくならない**：小さくできないファイルはコピーされ、"Already compact" と表示されます。結果は元のファイルの隣に `name_compressed.ext` として保存されます。
- **有利なときは元の形式で**：JPG、WebP、AVIF、HEIC は形式をそのまま保ちます。PNG と TIFF は Light では可逆のまま、Balanced 以上では JPG（透過があれば WebP）になり、flipfile がそれを表示します（`PNG → JPG`）。
- **macOS と Windows は標準機能で対応**：動画と録音は `ffmpeg` があればそれで再エンコードし、なければ macOS では AVFoundation（ハードウェアエンコーダー。47 秒の 1080p 動画が 2〜8 秒）、Windows では Media Foundation を使います。Linux では `ffmpeg` が必要です。縦長の動画は縦長のままです。
- **吹き出しでまとめて表示**：ドロップ後にサイズ、削減量、**メリット**（空いた容量、収まるようになったアップロードや添付の上限）と**デメリット**を表示し、結果を開くボタンも出ます。

> Windows では、エクスプローラーから Alt を押しながらドラッグすると通常は「ショートカットの作成」になりますが、flipfile はドラッグされたファイルを読むだけで、元のファイルを移動・リンク・変更することはありません。Linux には Option/Alt リングがありません（Wayland では、別のアプリにフォーカスがあるときに押されたキーをアプリが読めないため）。代わりに Ring Workshop でレベルをリングに追加してください。

<a id="transcribe"></a>

### Transcribe

講義、会議、WhatsApp のボイスメッセージ、動画を **Music → Transcribe**（または **Video → Tools → Subtitles**）にドロップすると、話された言語のまま、flipfile が内容を書き起こします。

- **字幕**：**SRT**、**VTT**、**ASS**。動画と同じ名前（`lecture.mp4` → `lecture.srt`）なので、プレーヤーがすぐに読み込みます。1 文に 1 字幕、長い文は読点のあとで分け、2 行・7 秒を超えることはありません。
- **同期歌詞**：音楽プレーヤー用の **LRC**。1 文に 1 行（`song.mp3` → `song.lrc`）。
- **字幕ファイルも**：`.srt`、`.vtt`、`.ass`、`.ssa`、`.lrc`、YouTube の `.sbv` を同じリングにドロップすると、文字起こしではなく変換され、改行と斜体も保たれます。UTF-8、UTF-16、古い Windows の文字コードも読めます。
- **文字起こし**：**TXT**、**Word**、**Markdown**。短い段落に分け、各段落の最初の言葉から約 3 分の 1 秒以内のタイムスタンプを付けます（`meeting_transcript.docx`）。
- **話し声だけ**：無音、音楽、雑音を先に取り除くため（Silero VAD）、静かな 1 分間や歌が作り話の文章になることはありません。
- **どんな録音も**：MP3、M4A、WAV、FLAC、OGG、Opus のボイスメッセージ、AIFF、CAF、そして MP4、MOV、MKV、WebM の音声は flipfile 自身が読み込みます。それ以外の形式はシステムか `ffmpeg` を使います。最長 5 時間。
- **99 言語**を自動で判別（インドネシア語、英語、ジャワ語、マレー語、日本語など）。聞こえたとおりに書くため、人名や専門用語は音から推測した表記になることがあります。
- **続けて要点も**：Apple Intelligence 搭載の Mac なら、録音を **AI ✦** にドロップすれば文字起こしと要約が一度に済みます。
- **プライベートで高速**：OpenAI の [Whisper](https://github.com/openai/whisper) `small` モデル（約 190 MB、flipfile に同梱）が [whisper.cpp](https://github.com/ggml-org/whisper.cpp) で動きます。Apple シリコンでは GPU、それ以外ではプロセッサーを使います。円に進み具合が表示されます。

<sub>macOS 13 Ventura 以降、Windows 10 以降、Linux（x86-64 プロセッサーは AVX2 対応、2013 年以降のもの）。</sub>

<a id="ai-upscale"></a>

### AI Upscale

画像を **Upscale**（*Photo → Tools*）にドロップし、種類を選びます。写真と文字では正反対のものが必要です。写真は細部を描き足してほしいし、文字は 1 文字たりとも作り出してほしくない。だから 3 種類あります。

- **Photo 2× · 4×**：写真を大きく、*そして*きれいに。色はその写真のまま。
  - **元の色を少しだけ鮮やかに**：色は写真本来のもの。くすんだ色に少し生気を、画像全体に少し透明感を与えますが、色相は変えません。
  - **近くで見てもくっきり自然**：[Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN) x4plus と [4xNomos8kSC](https://github.com/Phhofm/models/releases/tag/4xNomos8kSC)（実写真でさらに学習させた x4plus）をブレンド。拡大しても葉や布や肌はくっきりしたまま写真らしさを保ち、JPEG のノイズは取り除かれ、少しぼやけた写真はシャープになります。
  - **顔は HD で**：顔をひとつずつ見つけ（Mac では Vision、それ以外では [YuNet](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet)）、[4xFaceUpSharpLDAT](https://github.com/Phhofm/models/releases/tag/4xFaceUpDAT_Series) で描き直します。目、まつ毛、眉、髪、肌はくっきりと、眼鏡やアクセサリー、顔立ちはそのままです。小さい顔や傷んだ顔は、先に [RestoreFormer++](https://github.com/wzhouxiff/RestoreFormerPlusPlus) で復元します。
- **Text 2× · 4×**：書類、スクリーンショット、チャット、ポスター。文字を読み取り（Mac では Vision、Windows では標準の OCR）、確実に読めた言葉は最も近いフォント・サイズ・太さ・インクの色で、画像そのものの背景の上にくっきりと**打ち直します**（表の青い行は青いまま）。先に JPEG のざらつきを取り除き（[FBCNN](https://github.com/jiaxi-jiang/FBCNN)）、図形や罫線は忠実に拡大します。打ち直すのは、2 回の読み取り結果が一致し、実在する単語（または数字、日付、住所）の場合だけです。自信のない語、デザイン文字、ごく小さな文字は元のピクセルのままシャープにします。言葉を作り出すことは決してありません。
- **Plain 2× · 4×**：大きくするだけ。質感と顔は保ち、色はまったく変えません。

白黒やセピアの写真に色を付けるには、**Colorize**（*Photo → Tools*）にドロップします。[DDColor](https://github.com/piddnad/DDColor) が色を加え、写真本来の光と影、細部は保たれます。すでにカラーの写真はそのままです。

形式は元と同じ（`photo_2x.jpg` は JPG のまま、`logo_4x.png` は透過を保持）で、最大 **200 MP** まで出力できます。処理はあなたのハードウェアで行われます。Mac では Neural Engine と GPU、Windows では DirectX 12 対応の GPU（DirectML）、Linux ではプロセッサーです。

Upscale Photo はカメラが写していなかったものを取り戻すのではなく、もっともらしい細部を描きます。Upscale Text は言葉を打ち直すため、フォントは最も近いオープンフォントかシステムフォントで、元のフォントとは限りません。

<sub>Upscale Text が言葉を打ち直すのは macOS と Windows です。Linux（システムの OCR がまだない）では文字を忠実に拡大してきれいにします。</sub>

<a id="ai-summary"></a>

### AI Summary

40 ページの報告書を読む時間がない？ ロビーの **AI ✦** にドロップしてください。円の横にガラスのパネルが開き、**Apple Intelligence** がその場で解説します。書類の種類、見出し、いちばん大事なこと、要点、重要な数字（金額、日付、締め切り）、誰がいつやるかの ToDo、そしてトピックです。

- **どんな書類も**：PDF、Word、PowerPoint、Excel、Markdown、ウェブページ、電子書籍、文字のスキャンや写真、そして録音と動画（先に文字起こし）。
- **長い書類も**：少しずつ読み進め、そのメモを順に表示します。本の場合は、まず最も重要な箇所に絞り込みます。
- **何でも質問**：質問を入力するか、提案された質問をタップすると、書類そのものから答えます（書かれていなければ「書類には書かれていません」と正直に答えます）。
- **あなたの言語で**：書類と同じ言語で書かれ、ワンクリックで Mac の言語に翻訳、また元に戻せます。
- **残しておく**：コピー（`⌘C`）するか、元のファイルの隣に `name_summary.md` として保存（`⌘S`）。

<sub>Apple シリコン搭載で macOS 26 以降、Apple Intelligence をオンにした Mac が必要です。それ以外の環境ではスライス自体が表示されません。</sub>

<a id="office-word-excel-powerpoint"></a>

### Office：Word、Excel、PowerPoint

<img align="right" src="docs/media/excel-to-pdf.webp" width="44%" alt="flipfile が Excel から印刷した損益計算書。ルピアの会計表示形式と二重下線の合計">

- **Word → PDF** は Word と同じページ割りで、**PDF → Word** は編集可能（本物の表、段組み、ヘッダーとフッター、自動のページ番号）。
- **Excel → PDF** は Excel の印刷どおり：ページ設定、繰り返しのタイトル行、結合セル、ロゴ、そして**Excel の表示どおりの数字**。会計やルピアの表示形式も、地域の区切り記号で出力します。
- **PowerPoint → PDF / 画像 / Word の配布資料**（発表者ノート付き）、そして**何でも → PowerPoint**：PDF、写真、書類、表がスライドになります。
- **PDF の結合**：複数の PDF（必要なら写真も）を **PDF** にドロップすると、ドロップした順にひとつの PDF になります。ページはそのままコピーされるので文字は文字のまま。写真は周りの書類と同じサイズのページになります。
- **WORD OCR**：書類のスキャンや写真を、パソコン自身の文字認識で読み取って編集できる Word に。スキャン画像を文字の背後に残すので、印鑑や署名も消えません。
- **書類とデータ**：Markdown、TXT、HTML、RTF、EPUB、ODT。Excel、CSV、TSV、JSON、YAML、XML、SQL、Markdown の表を、どの方向にも変換。
- **PDF ツール**（Office → PDF）：**Split** で全ページを個別の PDF に、**Rotate** で全ページを 90 度回転（ファイルのほかの部分は変わりません）、**Images** で中の画像を取り出し（写真は PDF に保存された JPEG そのもの、全ページにあるロゴは 1 回だけ）、**Unlock** で自由に開けるのに印刷やコピーが禁止された PDF の制限を解除。開くのにパスワードが必要な PDF はロックされたままです。**PDF** にドロップした複数の PDF は、入力可能なフォームとしおりごと結合されます。
- **Searchable**（Office → PDF）：スキャンした PDF や書類の写真を、文字を検索・選択・コピーできる PDF に。パソコン自身の文字認識で読み取った言葉をスキャンの上に見えないように書き込むので、ページの見た目はまったく変わりません *（macOS と Windows）*。
- **Numbers** と **Watermark**（Office → PDF）：全ページの下部にページ番号を、または好きな言葉（"CONFIDENTIAL"、"DRAFT"）を全ページに淡く半透明で入れます。どちらも回転したページでも正しい向きになります。
- **Pages**（Office → PDF）：PDF のページが円の横のカードに並びます。ドラッグで並べ替え、回転、一部の削除をして、元のファイルの隣に新しい PDF として保存します。各ページは文字、リンク、フォームのフィールドごとそのまま残ります。

Microsoft Office や LibreOffice がインストールされていればそれを使い、なければ flipfile 独自のエンジン（[Typst](https://typst.app) と PDFium がベース）が処理します。**どちらの場合もインストール不要です。**[エンジンの詳細（英語）↓](README.md#office-in-detail)

<br clear="right">

<a id="photos"></a>

### 写真

- **20 形式**の読み書き：JPG、PNG、WebP、HEIC、AVIF、JPEG XL、TIFF、BMP、GIF、ICO、ICNS、TGA、EXR、HDR、QOI、PPM、SVG。PSD、JPEG 2000、camera RAW の読み込み。
- **Remove BG** *（macOS 14+）*：macOS Vision がオフラインで被写体を切り抜き、透過 PNG にします。
- **指定サイズへの圧縮**（1 MB · 500 KB · 200 KB · 100 KB）や**可逆圧縮**、**変形**（回転、反転、グレースケール）、**Square 1:1**（JPG/BMP は白、それ以外は透明で余白を追加）、複数の写真から**アニメーション GIF**、写真から **Slides**、**Clean EXIF**（GPS やカメラの情報を削除。JPG と PNG は画質劣化なし）。
- **アニメーションはそのまま**：アニメーション GIF、WebP、PNG を GIF、WEBP、PNG に変換しても、すべてのフレームとタイミングを保ちます（アニメーション GIF を WebP にすると、たいていサイズはごく一部に。PNG は APNG になります）。
- **色は正しく**：Display P3 の写真（iPhone、Mac のスクリーンショット）は sRGB に変換するので、どこで見ても同じ色に見えます。

<a id="photo-editor"></a>

### Photo Editor

写真を **Edit**（*Photo* リング）にドロップすると、円の横のカードで開きます。

- **Adjust**：明るさ、コントラスト、彩度、色温度。それぞれの効果がわかるトラック付き。スライダーをダブルクリックするとリセットされます。
- **Looks**：Vivid、Bright、Warm、Cool、Dramatic、Fade、Mono、Noir。どれもあなたの写真でプレビューできます。ルックはスライダーを設定するので、そこから微調整できます。
- **Crop & Rotate**：四隅をドラッグするか、比率を固定（Square、4:5、3:4、2:3、9:16、4:3、3:2、16:9、元の比率）。回転・反転すると切り抜き枠も追従します。
- **Resize**：幅または高さを正確に、75 / 50 / 25 %、または長辺（3840 · 2560 · 1920 · 1280 · 1080 px）。新しいサイズに合わせて画面上の写真が縮み、拡大されることはありません。
- **Undo / redo**（<kbd>⌘ Z</kbd> / <kbd>⇧ ⌘ Z</kbd>、Windows と Linux では <kbd>Ctrl Z</kbd> / <kbd>Ctrl Y</kbd>）、<kbd>\\</kbd> を押し続けるか **Hold to compare** で調整前を表示、**Cancel** は編集を破棄する前に確認します。
- **Save** で元のファイルの隣に `photo_edited.jpg` を書き出します。フル解像度で、形式も元のまま（HEIC、透過付き PNG、WebP など。camera RAW と PSD は JPG）。円に **Saved** と表示され、クリックするとファイルを表示します。<kbd>⌘ S</kbd> / <kbd>Ctrl S</kbd> で保存して編集を続けられます。
- **S · M · L** と角のハンドルでエディターの大きさを変えられ、その大きさは記憶されます。

プレビューは保存される写真と同じ計算で作られるので、見たままの仕上がりになります。

<a id="video--audio"></a>

### 動画と音声

- **動画**：MP4、MOV、WEBM、MKV、AVI、FLV、**GIF クリップ**。**Mute**、**音声の抽出**、**1080p / 720p**、**Compress**、**Subtitles**。
- **音声**：MP3、WAV、M4A（AAC）、FLAC、OGG、AIFF、OPUS、AAC、CAF、ALAC、WMA。動画をどれかの音声形式にドロップすると、音声トラックを取り出せます。
- **システムが許す範囲で標準対応**：`ffmpeg` があればそれを使います（すべての形式とツール）。ない場合、macOS は WAV、M4A、AAC、ALAC、FLAC、AIFF、CAF、MP4、MOV の変換と Mute、1080p、720p、Compress を自前で行い、Windows は MP4、Mute、1080p、720p、Compress を行います。Windows でのそのほかの音声変換と、Linux での動画と音声には `ffmpeg` が必要です。

<a id="archives"></a>

### アーカイブ

ファイルやフォルダーごと、ロビーの **Files** にドロップします。

- **まとめる**：**ZIP**、**7Z**、**TAR.GZ**、さらに **More** の中に TAR、TAR.XZ、TAR.ZST、TAR.BZ2。ドロップしたものはすべて隣のひとつのアーカイブにまとまります：フォルダーなら `Photos.zip`、ファイル 1 つなら `report.zip`、複数なら `Archive.zip`。フォルダーの構造、更新日時、権限、リンクは保たれ、`.DS_Store` と `Thumbs.db` は除外されます。ZIP はファイルごとにコアを分けて圧縮し、写真や動画などすでに圧縮されたファイルはそのまま格納します。7Z はすべてのコアで LZMA2 を使います。
- **展開**：ZIP（Deflate64、BZip2、LZMA、XZ、Zstandard を含む）、7Z、TAR、TAR.GZ、TAR.XZ、TAR.ZST、TAR.BZ2、TAR.LZ、単体の `.gz`、`.xz`、`.zst`、`.bz2` は flipfile 自身が読み込みます。RAR、ISO、CAB、XAR、CPIO、DEB はシステムに入っている展開ツールで開きます（macOS、そして RAR は Windows 11）。中身がファイルかフォルダー 1 つだけのアーカイブはそれをそのまま、そうでなければアーカイブと同じ名前のフォルダーに展開します。
- **変換**：アーカイブを別のアーカイブ形式にドロップすると、中身はそのままで変換されます（`photos.rar` → `photos.zip`）。
- **パスワード**：**ZIP · password**（Files リング）と **7Z · password**（More の中）は、ドロップしたものを AES-256 で暗号化します。7Z はファイル名も隠します。flipfile はパスワードを 2 回入力させ、保存することはありません。そこにドロップしたアーカイブには暗号化したコピー（`photos_locked.zip`）が作られます。**Extract** は暗号化された ZIP や 7Z のパスワードを尋ね、間違っていれば再度尋ねます。受け取った人は flipfile、7-Zip、WinRAR、Keka で AES の ZIP を開けます。macOS と古い Windows の標準の展開機能は、古い ZipCrypto 方式しか読めません。
- **どんなダウンロードでも安全**：展開先のフォルダーの外には何も書き込まず（"zip slip" なし）、外を指すリンクは捨て、ディスクを埋め尽くすようなアーカイブは止め、失敗しても展開途中のものは残しません。パスワード付きのアーカイブはそのように報告します。

<a id="fonts"></a>

### フォント

**Files → Fonts** はデスクトップ用フォントをウェブフォントに、またその逆に変換します：**WOFF2**（最小、ウェブサイト用）、**WOFF**、またはインストール用の **TTF/OTF**。TrueType のアウトラインは WOFF2 本来の方式で書き換えるので（Google のエンコーダーと同じ変換）、400 KB の TTF はたいてい約 140 KB になります。すべてのテーブルは変更されずに戻るため、ヒンティング、カーニング、可変軸、カラーグリフもそのままです。デスクトップ用の形式はフォントのアウトラインで決まります：TrueType なら `.ttf`、PostScript（CFF）なら `.otf`。フォントコレクション（`.ttc`）は変換できません。

<a id="make-it-yours"></a>

### 自分好みに

- **Ring Workshop**（<kbd>⌘ ,</kbd> / <kbd>Ctrl ,</kbd>）：すべてのリングを並べ替えたり、すぐ開く 3〜10 枠の **Direct Ring** に切り替えたりできます。内蔵のプロファイル（*Designer & Web*、*Developer & Data*、*Office & Docs*、*Creator & Media*）と、自作のプロファイル。
- <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd> で画像やコピーしたファイルを**貼り付け**。<kbd>⌘ ⇧ K</kbd> / <kbd>Ctrl ⇧ K</kbd> でどこからでも flipfile を**表示・非表示**。
- **メニューバー / トレイ**：**Keep on Top**（円をほかのウィンドウより前面に）、**Show in Dock**（macOS）、最近の変換、**Undo**（結果はゴミ箱に移るので元に戻せます）、標準のサイズと画質。
- **ワンクリックでアップデート**。署名・検証済みで、アプリの中から。
- **ネイティブのガラス**：macOS 26 では透明な Liquid Glass で、Ring Workshop でカラーテーマも選べます。Windows と Linux ではほぼ不透明な円にして、どんなウィンドウの上でもラベルが読みやすいようにしています。

<br>

<a id="download"></a>

## ダウンロード

最新版は **[Releases](https://github.com/wcksnrdn/flipfile/releases/latest)** から入手できます（約 600 MB、Linux では最大 700 MB。大半は高画質化、カラー化、文字起こし用の AI モデルです）。

| お使いのパソコン | インストール方法 |
|---|---|
| **macOS**（Apple シリコンと Intel） | `brew install wcksnrdn/tap/flipfile` |
| **Windows** 10 / 11 | `winget install wcksnrdn.flipfile` · または `flipfile_x.y.z_x64-setup.exe` |
| Apple シリコン（M1〜M4）搭載の Mac | `flipfile_x.y.z_aarch64.dmg` |
| Intel 搭載の Mac | `flipfile_x.y.z_x64.dmg` |
| **Linux** | Debian/Ubuntu `.deb` · Fedora `.rpm` · どのディストリビューションでも `.AppImage` |

1 行でインストールすることもできます：

```bash
# macOS & Linux
curl -fsSL https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.sh | sh
```

```powershell
# Windows 10 / 11 (PowerShell)
irm https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.ps1 | iex
```

<details>
<summary><b>初回起動：「can't be verified」や「Windows protected your PC」と出たら</b></summary>

flipfile はまだ Apple の公証も Windows のコード署名も受けていない（有料の証明書が必要なため）ので、初回起動だけクリックがひとつ増えます：

- **macOS**：flipfile を開いて **Done** をクリックし、**System Settings → Privacy & Security** で **Open Anyway** をクリック。1 回だけです。
- **Windows**：**More info → Run anyway** をクリック。
- **Linux**：`sudo apt install ./flipfile_*.deb`、`sudo dnf install ./flipfile-*.rpm`、または AppImage に `chmod +x` を付けて実行。

</details>

<details>
<summary><b>ダウンロードしたファイルを検証する</b></summary>

上の警告は、まだ有料の証明書がないという意味で、何かが検出されたわけではありません。ファイルはご自身で確認できます：

- **ビルドの来歴**：すべてのインストーラーはタグ付きのコミットから GitHub Actions でビルドされ、署名付きの証明が付いています。`gh attestation verify flipfile_x.y.z_aarch64.dmg --repo wcksnrdn/flipfile` で作成元のワークフローとコミットが表示され、ファイルが改変されていれば失敗します。
- **チェックサム**：リリースページの `SHA256SUMS.txt` と `shasum -a 256 -c SHA256SUMS.txt --ignore-missing` で照合します（Windows：`certutil -hashfile <file> SHA256`）。
- **オフラインテスト**：Wi-Fi をオフにしても、すべての機能が動きます。

詳細は [SECURITY.md](SECURITY.md#verify-your-download)（英語）をご覧ください。

</details>

<br>

<a id="how-to-use"></a>

## 使い方

1. ファイルをガラスの円に**ドラッグ**します。周りに**ロビー**が開きます：**Photo · Office · Video · Music · Files**（Apple Intelligence 搭載の Mac では **AI ✦** も）。
2. 部屋の方向を**指して**入り、続いて形式やツールを指します。**Back ‹** スライスは入ってきた場所にあるので、戻るのは小さな動きひとつです。
3. **離します。**結果は元のファイルの隣に表示されます。円をクリックすると開きます。

ドラッグ中に <kbd>⌥ Option</kbd> / <kbd>Alt</kbd> を押したままにすると、代わりに**圧縮レベル**とサイズのプリセットが表示されます。

<details>
<summary><b>すべてのリングとスライス</b></summary>

| リング | スライス |
|---|---|
| **ロビー** | **Photo** · **Office** · **Video** · **Music** · **Files** · **AI ✦** *（要約、macOS）* |
| **Photo** | JPG · PNG · WEBP · HEIC · PDF · **Edit** *（Photo Editor）* · **Formats •••** · **Tools ✦** · Back ‹ |
| **Photo → Formats** | AVIF · TIFF · GIF · BMP · ICO *（マルチ）* · ICNS *（macOS）* · **Pro / 3D •••** · Back ‹ |
| **Photo → Formats → Pro / 3D** | JPEG · TGA *（ゲーム）* · EXR *（32f HDR）* · HDR *（RGBE）* · QOI *（高速）* · JXL *（可逆）* · PPM *（netpbm）* · SVG *（埋め込み）* · Back ‹ |
| **Photo → Tools** | **Compress** *（指定サイズ）* · **Remove BG** *（macOS）* · **Upscale** *（Photo · Text · Plain、2× / 4×）* · **Colorize** *（白黒）* · **Transform** · **Square 1:1** · **GIF anim** · **Slides** *（pptx）* · **Clean EXIF** · Back ‹ |
| **Photo → Tools → Compress** | Auto · 1 MB max · 500 KB max · 200 KB max · 100 KB max · Lossless · Back ‹ |
| **Photo → Tools → Transform** | Rotate 90° › · Rotate ‹ 90° · Rotate 180° · Flip horiz · Flip vert · B&W gray · Back ‹ |
| **Office** | PDF · WORD *（docx）* · **WORD OCR** · EXCEL *（xlsx）* · **SLIDES** *（pptx）* · CSV · **Docs •••** · **Data •••** · **PDF Tools ✦** · Back ‹ |
| **Office → Docs** | MD · TXT · HTML · RTF · EPUB · ODT · Back ‹ |
| **Office → Data** | JSON · TSV · YAML · XML · SQL *（insert）* · MD *（表）* · Back ‹ |
| **Office → PDF Tools** | Split *（ページ分割）* · Rotate *（90° ›）* · Images *（抽出）* · Unlock *（制限解除）* · Searchable *（OCR）* · Numbers · Watermark · Pages *（並べ替え）* · Back ‹ |
| **Video** | MP4 · MOV · WEBM · MKV · AVI · **GIF** *（クリップ）* · **Tools ✦** · Back ‹ |
| **Video → Tools** | **Compress** · **Mute** · **Audio** *（抽出）* · **1080p** · **720p** · FLV · **Subtitles ✦** · Back ‹ |
| **Music** | MP3 · WAV · M4A *（AAC）* · FLAC · OGG · **More •••** · **Transcribe ✦** · Back ‹ |
| **Music → More** | AIFF · OPUS · AAC · CAF · ALAC *（可逆）* · WMA · Back ‹ |
| **Transcribe** / **Subtitles** | SRT *（字幕）* · VTT *（ウェブ字幕）* · LRC *（歌詞）* · ASS *（スタイル付き）* · TXT *（文字起こし）* · WORD *（文字起こし）* · MD *（メモ）* · Back ‹ |
| **Files** | ZIP · 7Z *（最小）* · TAR.GZ · **Extract** *（展開）* · ZIP *（パスワード）* · **More •••** · **Fonts** · Back ‹ |
| **Files → More** | TAR *（無圧縮）* · TAR.XZ *（小さい）* · TAR.ZST *（速い）* · TAR.BZ2 · 7Z *（パスワード）* · Back ‹ |
| **Files → Fonts** | TTF/OTF *（デスクトップ）* · WOFF *（ウェブ）* · WOFF2 *（ウェブ、小さい）* · Back ‹ |
| **⌥ / Alt リング** | **Light** · **Balanced** · **Strong** · **Extreme** · 50% · 1080p · 720p · Original |

リングが切り替わるのはスライスに*入ったとき*だけなので、手を止めている間に行ったり来たりすることはありません。

</details>

<details>
<summary><b>キーボードショートカット</b></summary>

| ショートカット | 動作 |
|---|---|
| <kbd>⌘ ⇧ K</kbd> / <kbd>Ctrl ⇧ K</kbd> | どこからでも flipfile を表示 / 非表示 |
| <kbd>⌘ ,</kbd> / <kbd>Ctrl ,</kbd> | Ring Workshop を開く / 閉じる |
| <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd> | 画像やコピーしたファイルを貼り付け |
| <kbd>⌥ Option</kbd> / <kbd>Alt</kbd> *（ドラッグ中に押したまま）* | 圧縮レベル（サイズ付き）とサイズのプリセット |
| <kbd>Esc</kbd> | 貼り付けの取り消し、Ring Workshop を閉じる、Photo Editor のキャンセル |
| <kbd>⌘ Q</kbd> / <kbd>Ctrl Q</kbd> | 終了 |

</details>

<details>
<summary><b>貼り付け、結果、トレイ、標準サイズ</b></summary>

**貼り付け**：円をクリックし、<kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd> を押して、形式を指して**クリック**します。コピーした画像は **Downloads** に `Clipboard 2026-10-20 at 14.03.12.png` として保存され、コピーしたファイルはドロップしたときと同じく元のファイルの隣で変換されます。<kbd>Esc</kbd> か中央のクリックで取り消せます。

**変換のあと**：数秒以内に円をクリックすると結果を表示します。円を押したままドラッグすると好きな場所に動かせます。円の横の吹き出しが、失敗した理由をファイルごとに、そして圧縮で得たものと失ったものを説明します。

**メニューバー / トレイ**

| 項目 | 内容 |
|---|---|
| Show / Hide flipfile | ウィンドウを前面に出す、または隠す |
| Keep on Top | 円をほかのウィンドウより前面に保つ |
| Show in Dock | *（macOS）* チェックを外すとメニューバーだけに常駐し、Dock と Cmd+Tab には出ません |
| Ring Workshop… | リング、ワークスペースのプロファイル、macOS では Ring Look をカスタマイズ |
| Recent Conversions | 最近の 10 件の結果。クリックで表示。*Clear History* で一覧を消去 |
| Undo Last Conversion | 直近の結果を**ゴミ箱**に移すので、まだ元に戻せます |
| Resize, Quality | すべての変換の標準設定（下記） |
| Check for Updates… | 新しいリリースを今すぐ確認 |
| Quit flipfile | アプリを終了 |

macOS ではアイコンが明るい・暗いメニューバーに合わせて変わります。Windows では左クリックで表示・非表示、右クリックでメニューを開きます。Linux ではメニューが唯一の入り口です。

**すべての変換の標準サイズと画質**（トレイのメニュー）：

| Resize | Quality *（JPG、AVIF、PDF）* |
|---|---|
| Original Size *（標準）* | Best (95%) |
| 50% | High (90%) *（標準）* |
| Max 3840 px (4K) | Balanced (80%) |
| Max 1920 px (Full HD) | Smaller File (65%) |
| Max 1280 px (HD) | |
| Max 800 px | |

変更すると、円に `1080p · 80%` のような小さなバッジが表示されます。画像が拡大されることはありません。⌥ / Alt リングの**サイズのプリセット**に直接ドロップすると、写真は元の形式のままサイズが変わります。プリセットを指してからキーを離し、続けて形式にドロップすると、サイズ変更*と*変換が同時にできます。

</details>

<br>

<a id="supported-formats"></a>

## 対応形式

**150 を超える形式、ツール、変換**を、すべてあなたのパソコンで処理します。

<details open>
<summary><b>📸 写真と画像</b></summary>

| 形式 | 拡張子 | 読み込み | 書き出し | 備考 |
|---|---|:---:|:---:|---|
| **JPEG / JPG** | `.jpg`, `.jpeg` | ✓ | ✓ | High/Best では色の解像度を落とさない。サイズ優先の画質では MS-SSIM で調整 |
| **PNG** | `.png` | ✓ | ✓ | 可逆。Compress と Lossless ではマルチコアの `oxipng` で最適化 |
| **WebP** | `.webp` | ✓ | ✓ | 非可逆（Quality に従う、スクリーンショット向け調整あり）または可逆 |
| **HEIC / HEIF** | `.heic`, `.heif` | ✓ | ✓ *（macOS）* | Display P3 / sRGB。macOS ではハードウェアでエンコード |
| **AVIF** | `.avif` | ✓ | ✓ | AV1 圧縮。macOS のエンコーダー、それ以外は rav1e |
| **TIFF** | `.tiff`, `.tif` | ✓ | ✓ | Compress では Deflate で可逆圧縮 |
| **BMP** | `.bmp` | ✓ | ✓ | アルファがなければ 24 ビット |
| **GIF** | `.gif` | ✓ | ✓ | 1 フレーム。複数の写真 → アニメーション GIF |
| **Windows ICO** | `.ico` | ✓ | ✓ | 16〜256 px を 1 つのアイコンに |
| **Apple ICNS** | `.icns` | — | ✓ | 16〜1024 px の Retina サイズ |
| **SVG** | `.svg` | — | ✓ | 可逆 PNG データを包んだ SVG |
| **TGA** | `.tga` | ✓ | ✓ | ゲームや VFX のテクスチャ、24/32 ビット |
| **OpenEXR** | `.exr` | ✓ | ✓ | 32 ビット浮動小数点 HDR |
| **Radiance HDR** | `.hdr` | ✓ | ✓ | RGBE HDR |
| **QOI** | `.qoi` | ✓ | ✓ | 高速な可逆圧縮 |
| **JPEG XL** | `.jxl` | ✓ | ✓ | 非可逆・可逆ともどの OS でも読み込み、書き出しは可逆 |
| **Netpbm PPM** | `.ppm` | ✓ | ✓ | Portable Pixmap |
| **Photoshop PSD** | `.psd` | ✓ *（OS のコーデック）* | — | 統合した画像 |
| **JPEG 2000** | `.jp2`, `.j2k` | ✓ *（OS のコーデック）* | — | |
| **Camera RAW** | `.dng`, `.cr2`, `.cr3`, `.nef`, `.arw`, `.orf`, `.rw2`, `.raf` | ✓ *（OS のコーデック）* | — | Canon、Nikon、Sony、Apple、Fuji、Olympus、Panasonic |

</details>

<details>
<summary><b>✨ 写真ツール</b></summary>

| ツール | スライス | できること |
|---|---|---|
| **圧縮レベル** | ⌥ / Alt リング | Light · Balanced · Strong · Extreme。ドロップ前にサイズを表示 |
| **指定サイズへの圧縮** | `1 MB` · `500 KB` · `200 KB` · `100 KB` | 必ずそのサイズ未満に。必要に応じて画質、次に解像度を下げる |
| **Lossless / Auto** | `Lossless` · `Auto` | `oxipng` / 可逆 WebP / Deflate で 1 ピクセルも変えずに、または自動で小さく |
| **AI Upscale** | `Upscale ›` `Photo` · `Text` · `Plain`（2× / 4×） | Photo：質感と顔、元の色を少し鮮やかに。Text：文字を読み取ってくっきり打ち直す。Plain：大きくするだけ。形式はそのまま、最大 200 MP |
| **AI Colorize** | `Colorize` | 白黒やセピアの写真をカラー化（DDColor）。サイズと形式はそのまま |
| **背景の削除** | `Remove BG` *（macOS 14+）* | macOS Vision で被写体を透過 PNG に |
| **変形** | `Rotate` · `Flip` · `B&W` | 90°/180° 回転、反転、グレースケール。ファイルの形式のまま |
| **Square 1:1** | `Square 1:1` | 切り抜かずに余白を足して正方形に（JPG/BMP は白、それ以外は透明） |
| **アニメーション GIF** | `GIF anim` | 複数の写真 → ループする GIF |
| **Slides** | `Slides` | 写真 1 枚 → 16:9 のスライド 1 枚。複数 → 1 つのプレゼンテーション |
| **メタデータの削除** | `Clean EXIF` | EXIF、GPS、XMP、IPTC、コメントを削除。JPG と PNG は画質劣化なし、カラープロファイルは保持 |

</details>

<details>
<summary><b>📄 書類と Office</b></summary>

| 形式 | 拡張子 | 読み込み | 書き出し | 備考 |
|---|---|:---:|:---:|---|
| **PDF** | `.pdf` | ✓ | ✓ | Typst と PDFium を内蔵。→ 編集できる Word、スライド、画像（200 dpi）。複数の PDF と写真 → 1 つの結合 PDF |
| **Word** | `.docx` | ✓ | ✓ | レイアウト、表、スタイル、画像。→ PDF、PPTX、MD、TXT、HTML、RTF、EPUB、ODT |
| **WORD OCR** | スキャンと写真 → `.docx` | ✓ | ✓ | macOS Vision / Windows の OCR。スキャン画像を背景に残す |
| **旧形式の Word** | `.doc`, `.dot` | ✓ | — | Word か LibreOffice がインストールされていれば |
| **PowerPoint** | `.pptx`, `.ppsx`, `.pptm`, `.potx` | ✓ | ✓ | → PDF、画像、Word の配布資料、アウトライン。何でも → スライド |
| **旧形式の PowerPoint** | `.ppt`, `.pps`, `.pot`, `.odp` | ✓ | — | PowerPoint か LibreOffice 経由（`.odp` のアウトラインは内蔵） |
| **Markdown / TXT / HTML / RTF / EPUB / ODT** | `.md`, `.txt`, `.html`, `.rtf`, `.epub`, `.odt` | ✓ | ✓ | どの方向にも。さらに → Word、PDF、スライド |
| **AI Summary** *（macOS）* | どんな書類、スキャン、録音も | ✓ | `.md` | この Mac の Apple Intelligence |

</details>

<details>
<summary><b>📊 表計算とデータ</b></summary>

| 形式 | 拡張子 | 読み込み | 書き出し | 備考 |
|---|---|:---:|:---:|---|
| **Excel** | `.xlsx`, `.xlsm` | ✓ | ✓ | すべてのシートを Excel の表示形式どおりに PDF に印刷 |
| **旧形式の Excel と Calc** | `.xls`, `.xlt`, `.ods` | ✓ | — | Excel か LibreOffice 経由 |
| **CSV / TSV** | `.csv`, `.tsv`, `.tab` | ✓ | ✓ | 区切り文字を自動判別。先頭のゼロを保持 |
| **JSON / YAML / XML** | `.json`, `.yaml`, `.yml`, `.xml` | ✓ | ✓ | レコード ⇄ 表 |
| **SQL** | `.sql` | — | ✓ | どんな表からも `CREATE TABLE` + `INSERT INTO` を生成 |
| **Markdown の表** | `.md` | ✓ | ✓ | GitHub 形式 |

</details>

<details>
<summary><b>🎬 動画、🎵 音声、🎙️ 音声認識</b></summary>

| 形式 / ツール | 読み込み | 書き出し | 備考 |
|---|:---:|:---:|---|
| **MP4**（H.264 + AAC）、**MOV**、**WEBM**（VP9 + Opus）、**MKV**、**AVI**、**FLV** | ✓ | ✓ | |
| **GIF クリップ** | ✓ | ✓ | 12 fps、Lanczos で縮小 |
| **Compress**（レベルまたは Video → Tools）、**Mute**、**音声の抽出**、**1080p**、**720p** | ✓ | ✓ | Mute と Compress は macOS と Windows で標準対応 |
| **MP3**、**WAV**、**M4A (AAC)**、**FLAC**、**OGG**、**AIFF**、**OPUS**、**AAC**、**CAF**、**ALAC**、**WMA** | ✓ | ✓ | 動画をドロップすると音声トラックを抽出 |
| **字幕 / 文字起こし** | 録音と動画 | SRT · VTT · ASS · LRC · SBV · TXT · DOCX · MD | Whisper `small`、99 言語 |
| **字幕ファイル** | SRT · VTT · ASS/SSA · LRC · SBV | SRT · VTT · ASS · LRC · SBV · TXT · DOCX · MD | 文字起こしではなく変換 |

*`ffmpeg` がインストールされていれば使います（すべての形式とツール）。ない場合：macOS は WAV、M4A、AAC、ALAC、FLAC、AIFF、CAF、MP4、MOV、Mute、1080p、720p、Compress、Windows は MP4、Mute、1080p、720p、Compress に対応。Linux の動画と音声には `ffmpeg` が必要です。字幕と文字起こしは、どの OS でも自前で音声を読み込みます。*

</details>

<details>
<summary><b>🗂️ アーカイブ</b></summary>

| 形式 | 拡張子 | 読み込み | 書き出し | 備考 |
|---|---|:---:|:---:|---|
| **ZIP** | `.zip`, `.zipx` | ✓ | ✓ | 全コアで Deflate。Deflate64、BZip2、LZMA、XZ、Zstandard、PPMd を読み込み |
| **7-Zip** | `.7z` | ✓ | ✓ | LZMA2、ソリッド、全コア。LZMA、BZip2、Deflate、PPMd、Zstandard を読み込み |
| **TAR** | `.tar` | ✓ | ✓ | GNU と POSIX、長いファイル名、リンク |
| **TAR.GZ / .XZ / .ZST / .BZ2 / .LZ** | `.tar.gz`, `.tgz`, `.tar.xz`, `.txz`, `.tar.zst`, `.tar.bz2`, `.tar.lz` | ✓ | ✓ *（LZ 以外）* | XZ と Zstandard は全コアで |
| **単体の圧縮ファイル** | `.gz`, `.xz`, `.zst`, `.bz2`, `.lz` | ✓ | — | `server.log.gz` → `server.log` |
| **RAR、ISO、CAB、XAR、CPIO、DEB、.Z** | `.rar`, `.iso`, `.cab`, … | ✓ | — | システムの展開ツール（bsdtar）経由。RAR は macOS と Windows 11 |
| **フォント** | `.ttf`, `.otf`, `.woff`, `.woff2` | ✓ | ✓ | WOFF2 は glyf 変換付き。テーブルはそのまま |

</details>

<details>
<summary><b>結果の保存先</b></summary>

flipfile がファイルを**上書きすることはありません**。同じ名前があれば `_2`、`_3`… を付けます。

| 操作 | 結果 |
|---|---|
| `photo.png` を JPG に変換 | `photo_converted.jpg`（元のファイルの隣） |
| 複数の画像や PDF → PDF / 複数の画像 → PowerPoint | `firstfile_merged.pdf` / `firstimage_merged.pptx` |
| Word / Excel / PowerPoint → PDF | `report_converted.pdf` |
| PDF → Word | `report_converted.docx` |
| 複数ページの PDF や Word → PNG | フォルダー `document_pages/` に `page-01.png` … |
| 圧縮レベル、指定サイズ、可逆 | `photo_compressed.jpg` · `photo_200kb.jpg` · `photo_lossless.png` |
| AI upscale | `photo_2x.jpg` / `photo_4x.jpg` |
| 背景の削除 / メタデータの削除 | `photo_nobg.png` / `photo_clean.jpg` |
| 回転 / 反転 / グレースケール / 正方形 | `photo_rotated.jpg` · `photo_flipped.jpg` · `photo_grayscale.jpg` · `photo_square.jpg` |
| 複数の画像 → アニメーション GIF | `firstimage_animated.gif` |
| 動画 → GIF / Mute / 1080p | `clip_animated.gif` · `clip_muted.mp4` · `clip_1080p.mp4` |
| Transcribe → SRT / VTT / TXT / Word / MD | `clip.srt` · `clip.vtt` · `clip_transcript.txt` · `clip_transcript.docx` · `clip_transcript.md` |
| AI Summary | `report_summary.md` |
| Files → ZIP / 7Z / TAR.GZ | `Photos.zip`（フォルダー）· `report.zip`（ファイル 1 つ）· `Archive.zip`（複数） |
| Extract | アーカイブの中のファイルかフォルダー、またはアーカイブと同じ名前のフォルダー |
| PDF → Split / Rotate / Images / Unlock | フォルダー `report_pages/` · `report_rotated.pdf` · フォルダー `report_images/` · `report_unlocked.pdf` |
| フォント → WOFF2 / WOFF / TTF | `Brand.woff2` · `Brand.woff` · `Brand.ttf`（同じ名前で隣に） |
| 字幕ファイル → 別の形式 | `film.vtt` · `film.ass` · `film.lrc` · `film_transcript.txt` |
| 貼り付けたクリップボードの画像 | `~/Downloads/Clipboard 2026-10-20 at 14.03.12.png` |

</details>

<details>
<summary><b>OS ごとの注意点</b></summary>

| | macOS | Windows | Linux |
|---|---|---|---|
| HEIC / AVIF の読み込み | 標準対応（ImageIO） | Microsoft Store の無料の **HEIF Image Extensions**（AVIF には **AV1 Video Extension** も）。足りなければ flipfile がお知らせします | 未対応 |
| HEIC の書き出し | ✓ | — | — |
| ⌥ / Alt 圧縮リング | ✓ | ✓ | トレイのメニューのプリセット |
| `ffmpeg` なしの動画 | MP4、MOV、Mute、1080p、720p、Compress | MP4、Mute、1080p、720p、Compress | `ffmpeg` が必要 |
| `ffmpeg` なしの音声 | WAV、M4A、AAC、ALAC、FLAC、AIFF、CAF | 圧縮レベルのみ | `ffmpeg` が必要 |
| Remove BG | macOS 14+ | — | — |
| WORD OCR | Vision | Windows.Media.Ocr | — |
| AI Summary | macOS 26 + Apple Intelligence | — | — |
| AI Upscale | Neural Engine + GPU | DirectX 12 GPU（DirectML） | CPU |
| Upscale Text の打ち直し | Vision OCR | Windows.Media.Ocr | —（忠実に拡大） |
| Transcribe | Apple シリコンでは GPU | CPU | CPU（AVX2） |
| ガラスの効果 | ネイティブの Liquid Glass（macOS 26+）、それ以前はぼかし | ほぼ不透明（CSS） | ほぼ不透明（CSS） |

</details>

<br>

<a id="privacy--security"></a>

## プライバシーとセキュリティ

flipfile は**オフライン**で動きます。ファイルがパソコンの外に出ることはなく、アカウントもテレメトリもありません。自動で行う唯一のネットワーク通信はアップデートの確認で、このリポジトリの GitHub Releases から `latest.json` を読むだけで、あなたやファイルについての情報は何も送りません。アップデートは、メンテナーの署名がある場合にだけインストールされます。このほかには、Ring Workshop で希望した場合にだけ、Translate の翻訳モデルを Hugging Face からダウンロードします。AI の要約は Apple Intelligence の**デバイス上**のモデルが書き、文字起こしと高画質化は同梱のモデルで動くので、ここでも何もアップロードされません。

<details>
<summary><b>保存されるデータの詳細</b></summary>

アプリのデータフォルダーに小さなファイルが 2 つあります：

| ファイル | 内容 |
|---|---|
| `history.json` | 直近 50 件の変換のパス（*Recent Conversions* と *Undo* 用） |
| `settings.json` | Resize と Quality の選択、Keep on Top、Show in Dock |

| OS | アプリのデータフォルダー |
|---|---|
| macOS | `~/Library/Application Support/com.satria.flipfile/` |
| Windows | `%APPDATA%\com.satria.flipfile\` |
| Linux | `~/.local/share/com.satria.flipfile/` |

Ring Workshop のレイアウト、ワークスペースのプロファイル、Ring Look は、あなたのパソコン上のアプリのウィンドウ自身のストレージ（`localStorage`）に保存されます。貼り付けたクリップボードの画像はまずアプリのキャッシュフォルダーに書き込まれ、そのコピーは次の貼り付けで置き換えられ、起動のたびに消去されます。トレイのメニューの *Clear History* で `history.json` を空にできます。ウィンドウの上にドラッグしたファイルは圧縮後のサイズを見積もるために読まれることがありますが、ドロップするまで変換されることも、その隣に何かが書き込まれることもありません。

</details>

<details>
<summary><b>層ごとのセキュリティ</b></summary>

flipfile はどこから来たファイルでも開くため、ひとつの層で問題が起きても安全なように作られています。

| 層 | 保護 |
|---|---|
| **Content Security Policy**（`tauri.conf.json`） | UI が実行できるのはアプリ自身のスクリプト、スタイル、フォントのファイルだけ。`eval` なし、インラインのスクリプトやイベントハンドラーなし、外部の画像・フレーム・ネットワーク通信なし。`default-src 'none'`。 |
| **開発サーバーの CSP**（`vite.config.ts`） | `tauri dev` は Vite の開発サーバーから同じポリシーを受けます（ホットリロードに必要なインラインのスクリプト・スタイルを除く）。 |
| **プロトタイプの凍結** | `freezePrototype` が webview でのプロトタイプ汚染攻撃を防ぎます。 |
| **最小権限のケーパビリティ**（`capabilities/`） | UI にできるのは、イベントの受信、拡大率の取得、ウィンドウの移動、ファイルの表示、flipfile 自身のコマンドの呼び出しだけ。要約パネルと通知の吹き出しは自分の役割しか果たせません。それ以外はすべて拒否されます。 |
| **アプリのコマンドも ACL の下に**（`build.rs`） | flipfile 自身のコマンドは `AppManifest` で宣言されているので、プラグインのコマンドと同じようにケーパビリティが適用されます。 |
| **ユーザーが許可したファイルだけ**（`src-tauri/src/state/grants.rs`） | バックエンドが変換するのは、ユーザーが実際にドロップまたは貼り付けたファイルだけで、UI が受け取る前にネイティブのイベントから記録されます。出力先のフォルダーは UI ではなく Rust 側で決めます。 |
| **入力のチェック** | 貼り付けた画像の名前は無害化され、ウィンドウの位置やサイズの値は範囲が確認されます。 |
| **メモリ安全なデコード** | 画像は Rust でデコードし、HEIC/AVIF は OS が、PDF は既知のリリースに固定した PDFium がデコードします。 |
| **固定されたダウンロード**（`scripts/fetch-*.mjs`） | PDFium、AI モデル、ONNX Runtime は SHA-256 で固定され、ビルドのたびに再確認されます。一致しなければビルドは止まります。 |
| **Office アプリを安全に実行**（`src-tauri/src/office/apps.rs`） | ファイルのパスは引数として渡し、スクリプトの文字列に埋め込むことはありません。実行には毎回時間制限があり、LibreOffice には一時的な専用プロファイルを使います。Word 文書はサイズ制限付きで読み（zip 爆弾対策）、外部リンクは決してたどらず、テキストはレイアウト前にエスケープします。 |
| **AI は別プロセスで**（`src-tauri/intelligence/main.swift`） | Apple Intelligence は小さなヘルパー `flipfile-ai` の中で動き、受け取るのは書類のテキストだけです。モデルが固まったりクラッシュしたりしても、アプリが巻き込まれることはありません。 |
| **オフライン** | テレメトリも外部コンテンツもなし。webview が通信できるのはアプリ自身だけです。 |

flipfile は**このリポジトリの GitHub Releases からだけ**ダウンロードしてください（またはそこを指す Homebrew の tap と Winget から）。脆弱性の報告は公開の Issue ではなく、[SECURITY.md](SECURITY.md) の方法でお願いします。

</details>

<br>

<a id="faq"></a>

## よくある質問

<details>
<summary><b>flipfile は本当に無料ですか？</b></summary>

はい。MIT ライセンスのオープンソースです。試用期間も Pro 版も透かしもアカウントもありません。

</details>

<details>
<summary><b>ファイルがどこかにアップロードされますか？</b></summary>

いいえ。変換、圧縮、高画質化、文字起こし、要約はすべてあなたのパソコンで行われます。Wi-Fi をオフにしても、すべて動きます。自動で行う唯一の通信は GitHub Releases へのアップデート確認です。翻訳モデルは、Ring Workshop で希望した場合にだけ Hugging Face からダウンロードされます。

</details>

<details>
<summary><b>なぜダウンロードが約 600 MB もあるのですか？</b></summary>

あとから何かをダウンロードしたりサーバーに送ったりしなくて済むよう、AI モデルを同梱しているからです：Whisper（文字起こし）が約 190 MB、高画質化と顔の復元が約 140 MB、Upscale Photo、Upscale Text（打ち直しに使うオープンフォントを含む）、Colorize が約 300 MB。さらに PDFium と、Office 文書用の組版エンジン Typst も含まれます。Windows と Linux では ONNX Runtime も同梱しています。

</details>

<details>
<summary><b>Microsoft Office、LibreOffice、ffmpeg は必要ですか？</b></summary>

書類には不要です。flipfile は Word、Excel、PowerPoint 用のエンジンを内蔵しています（古い `.doc`/`.xls`/`.ppt` には Office か LibreOffice が必要）。動画と音声は OS によります：macOS は一般的な形式を自前で処理し、Windows は MP4、Mute、1080p、720p、Compress を処理し、Linux には `ffmpeg`（`sudo apt install ffmpeg`）が必要です。`ffmpeg` を入れれば、どの OS でもすべての形式とツールが使えます。Transcribe は一般的な形式なら `ffmpeg` を必要としません。

</details>

<details>
<summary><b>初回起動時に Mac や PC が警告を出すのはなぜですか？</b></summary>

flipfile はまだ有料の Apple Developer ID や Windows のコード署名証明書で署名されていないため、Gatekeeper と SmartScreen が発行元を認識できないのです。何かが検出されたわけではありません。1 回だけのクリック手順は[初回起動](#download)を、ファイルを自分で確認する方法は[ダウンロードしたファイルを検証する](#download)をご覧ください。

</details>

<details>
<summary><b>Mac が必要な機能はどれですか？</b></summary>

AI Summary には Apple Intelligence 搭載の Mac（macOS 26、Apple シリコン）が、Remove BG には macOS 14+ が必要で、HEIC の書き出しは macOS 専用です。WORD OCR は macOS と Windows で使えます。Transcribe、AI Upscale、圧縮レベルを含め、それ以外はすべて Windows でも使えます。Linux では書類、写真、Transcribe、AI Upscale がすぐに使えます。動画と音声には `ffmpeg` が必要で、⌥ / Alt リングはまだありません（トレイのメニューの Resize / Quality を使ってください）。

</details>

<details>
<summary><b>アップデートの方法は？</b></summary>

flipfile は起動して数秒後にアップデートを確認します。新しい版があれば、ダイアログの **Update Now** をクリックしてください。トレイのメニューの **Check for Updates…** を選ぶか、`brew upgrade --cask flipfile` / `winget upgrade wcksnrdn.flipfile` を実行することもできます。Microsoft Store からインストールした場合は、Store がアップデートします。

</details>

<details>
<summary><b>変換できないファイルがありました。どうすれば？</b></summary>

円の横の吹き出しが、何が失敗したのか、その理由をファイルごとに説明します。よくある対処法は [Troubleshooting](README.md#for-developers)（英語）にあります。解決しなければ、ファイルの種類と OS を添えて [Issue を作成](https://github.com/wcksnrdn/flipfile/issues)してください。

</details>

<br>

## 開発者向け

flipfile の実行・ビルド・テストの方法、プロジェクトの構成、仕組み、Office エンジンの詳細、トラブルシューティングは[英語の README](README.md#for-developers) にあります。バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](CONTRIBUTING.md) をお読みください。

<br>

## 謝辞

flipfile は優れたオープンソースの成果の上に成り立っています：[Tauri](https://tauri.app)、[Typst](https://typst.app)、[PDFium](https://pdfium.googlesource.com/pdfium/)（[pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) 経由）、[whisper.cpp](https://github.com/ggml-org/whisper.cpp) と OpenAI の [Whisper](https://github.com/openai/whisper)、[Silero VAD](https://github.com/snakers4/silero-vad)、[Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN)、[RestoreFormer++](https://github.com/wzhouxiff/RestoreFormerPlusPlus)、[4xFaceUpSharpLDAT](https://github.com/Phhofm/models)、[YuNet](https://github.com/opencv/opencv_zoo)、[ONNX Runtime](https://onnxruntime.ai)、[Symphonia](https://github.com/pdeljanov/Symphonia)、[lopdf](https://github.com/J-F-Liu/lopdf)、[oxipng](https://github.com/shssoichiro/oxipng)、[rav1e](https://github.com/xiph/rav1e)、[4xNomos8kSC](https://github.com/Phhofm/models/releases/tag/4xNomos8kSC)、[FBCNN](https://github.com/jiaxi-jiang/FBCNN)、[DDColor](https://github.com/piddnad/DDColor)、[zip](https://github.com/zip-rs/zip2)、[sevenz-rust2](https://github.com/hasenbanck/sevenz-rust2)、[jxl-oxide](https://github.com/tirr-c/jxl-oxide)、[ttf-parser](https://github.com/harfbuzz/ttf-parser)。モデルのライセンスは [`src-tauri/models/LICENSES.md`](src-tauri/models/LICENSES.md) に記載しています。

<br>

<div align="center">

<img src="src-tauri/icons/128x128.png" width="64" alt="">

**flipfile** &nbsp;·&nbsp; Drop. Flip. Done.

[**無料でダウンロード**](https://github.com/wcksnrdn/flipfile/releases/latest) &nbsp;·&nbsp; [flipfile.satria.cloud](https://flipfile.satria.cloud)

<sub>[MIT](LICENSE) © wcksnrdn</sub>

<sub>このソフトウェアは、一部 Independent JPEG Group の成果に基づいています。</sub>

</div>
