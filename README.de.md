<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="120" alt="flipfile-Symbol">

# flipfile

### Datei ablegen. Auf ein Format zeigen. Fertig.

**Der Dateikonverter, der als ein einziger Glaskreis auf deinem Schreibtisch lebt.**<br>
Fotos, PDFs, Word, Excel, PowerPoint, Daten, Video, Audio, Scans und Aufnahmen,<br>
konvertiert, komprimiert, hochskaliert und transkribiert **direkt auf deinem Computer**.<br>
Kein Hochladen. Kein Konto. Kein Warten.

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

<img src="docs/media/hero.webp" width="100%" alt="flipfile-Intro: Eine Karte mit einem HEIC-Foto fällt auf den Glaskreis und dreht sich zu JPG, dann dreht sie sich immer schneller weiter und hinterlässt bei jeder Drehung eine Karte, bis die Karten aller Formate und Werkzeuge eine Wand bilden und der Zähler über 150 steigt; eine Welle dreht die Wand, und die Rückseiten der Karten bilden das flipfile-Logo und den Namen, mit No uploads, No account, Free & open source; dann falten sich die Karten zurück in die erste">

<br>

[English](README.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md) · **Deutsch** · [日本語](README.ja.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Bahasa Indonesia](README.id.md) · [Bahasa Melayu](README.ms.md)

[**Download**](#download) &nbsp;·&nbsp; [Neu](#whats-new) &nbsp;·&nbsp; [Funktionen](#features) &nbsp;·&nbsp; [Bedienung](#how-to-use) &nbsp;·&nbsp; [Formate](#supported-formats) &nbsp;·&nbsp; [Datenschutz](#privacy--security) &nbsp;·&nbsp; [FAQ](#faq) &nbsp;·&nbsp; [Website](https://flipfile.satria.cloud)

</div>

> [!NOTE]
> Dies ist eine Übersetzung der [englischen README](README.md) und kann hinter deren neuester Fassung zurückliegen. Namen von Schaltflächen, Menüs und Ringsegmenten bleiben englisch, genau so, wie die App sie anzeigt.

<br>

<a id="whats-new"></a>

## Neu in 0.16

> [!TIP]
> **Durchsuchbare PDFs.** Leg ein gescanntes PDF oder ein Foto eines Dokuments auf **Searchable** ab (Office → PDF Tools, macOS und Windows), und sein Text lässt sich durchsuchen, markieren und kopieren, während die Seite genau so aussieht wie vorher.

- **Mehr PDF-Werkzeuge**: **Numbers** auf jeder Seite, ein **Watermark** mit deinen eigenen Worten, und **Pages**, um Seiten in einer Karte neben dem Kreis neu zu ordnen, zu drehen oder wegzulassen. Zusammengeführte PDFs behalten ihre ausfüllbaren Formulare und Lesezeichen. [Mehr ↓](#office-word-excel-powerpoint)
- **Liquid glass** *(macOS)*: Der Kreis ist jetzt aus klarem Glas, und der Ring Workshop hat echtes Glas dahinter.
- **Ring Look** *(macOS)*: Farbthemen im Ring Workshop (Midnight, Ocean, Violet, Rose, Sunset, Forest oder deine eigenen Farben), dazu wie stark die Segmente mattiert sind und wie dunkel der Workshop ist.
- **Show in Dock** *(macOS)*: Entferne das Häkchen im Menü der Menüleiste, und flipfile bleibt nur in der Menüleiste. Gewünscht von [@beckermattan](https://github.com/beckermattan).

Alle Details im [CHANGELOG](CHANGELOG.md) (englisch).

<br>

## Warum flipfile

<table>
<tr>
<td width="33%" valign="top">

### 🔒 Privat von Grund auf
Jede Konvertierung läuft auf deinem Computer. Dateien verlassen ihn nie, es gibt kein Konto und keine Telemetrie, und alles funktioniert auch bei ausgeschaltetem WLAN.

</td>
<td width="33%" valign="top">

### ⚡ Sofort
Kein Hochladen, keine Warteschlange, kein „Dein Download startet in 30 Sekunden“. Auf den Kreis ziehen, auf ein Format zeigen, loslassen. Das Ergebnis landet neben dem Original.

</td>
<td width="33%" valign="top">

### 🧰 Kann alles
Über 150 Formate und Werkzeuge: iPhone-HEIC, PDF ⇄ Word, Excel und PowerPoint → PDF, Datenformate, Video, Audio, OCR, Komprimieren, Hochskalieren, Hintergrund entfernen, Untertitel und Transkripte.

</td>
</tr>
<tr>
<td width="33%" valign="top">

### ✦ KI auf deinem Gerät
**Transcribe** (Whisper), **AI Upscale** (auf Basis von Real-ESRGAN + Gesichtswiederherstellung) und **AI Summary** (Apple Intelligence) laufen lokal. Keine Credits, keine Cloud, kein Wasserzeichen.

</td>
<td width="33%" valign="top">

### 🖨️ Office, das wie Office aussieht
Word, Excel und PowerPoint werden zu PDFs, die wie die Originale aussehen, **ohne etwas zu installieren**: flipfile hat eine eigene Satz-Engine und nutzt Office oder LibreOffice, wenn du sie hast.

</td>
<td width="33%" valign="top">

### 💸 Kostenlos und Open Source
MIT-lizenziert, öffentlich von GitHub Actions gebaut, mit Prüfsummen und signiertem Herkunftsnachweis für jedes Installationsprogramm. Mac, Windows und Linux.

</td>
</tr>
</table>

<details>
<summary><b>flipfile im Vergleich zu Online-Konvertern</b></summary>

| | **flipfile** | Typische Online-Konverter |
|---|---|---|
| Wohin deine Dateien gehen | Nirgendwohin: konvertiert auf deinem Computer | Auf den Server eines anderen hochgeladen |
| Konto, Anmeldung | Keine | Für größere Dateien oft nötig |
| Freiminuten, Größenlimits, Tageslimits | Keine | Üblich |
| Warteschlangen | Keine | In Gratis-Tarifen üblich |
| Wasserzeichen und Werbung | Keine | Üblich |
| Funktioniert offline | Ja | Nein |
| Preis | Kostenlos (MIT) | Gratis-Stufe, dann ein Abo |

</details>

<br>

## So sieht es aus

<table>
<tr>
<td width="50%" valign="top">

**Ziehen, zeigen, loslassen**<br>
<sub>Bewege dich zu einem Format, sein Segment leuchtet auf, lass los. Das Ergebnis landet neben dem Original.</sub>

<img src="docs/media/drag.webp" width="100%" alt="Ein HEIC-Foto auf flipfile ziehen und über JPG loslassen">

</td>
<td width="50%" valign="top">

**Komprimieren, mit der Größe vorab**<br>
<sub>Halte beim Ziehen ⌥ Option / Alt gedrückt: Wähle eine Stufe und sieh die Größe, bevor du loslässt.</sub>

<img src="docs/media/compress.webp" width="100%" alt="Mit gedrückter Option-Taste erscheint der Komprimierungsring; das Foto wird 85 % kleiner">

</td>
</tr>
<tr>
<td width="50%" valign="top">

**Ein ganzer Stapel auf einmal**<br>
<sub>Wähle zehn Fotos, lege sie zusammen ab und sieh zu, wie sie nacheinander fertig werden.</sub>

<img src="docs/media/batch.webp" width="100%" alt="Zehn Fotos gleichzeitig in WEBP konvertiert, jedes bekommt ein Häkchen">

</td>
<td width="50%" valign="top">

**PDF → Word, das du bearbeiten kannst**<br>
<sub>Tabellen, Spalten, Kopfzeilen und Bilder werden nachgebaut, nicht als Bilder eingefügt.</sub>

<img src="docs/media/pdf.webp" width="100%" alt="Ein in Word konvertiertes und geöffnetes PDF, Tabelle und zwei Spalten hervorgehoben">

</td>
</tr>
<tr>
<td width="50%" valign="top">

**Scans und Fotos → Text**<br>
<sub>WORD OCR liest Belege und gescannte Seiten mit der Texterkennung deines eigenen Computers.</sub>

<img src="docs/media/ocr.webp" width="100%" alt="Das Foto eines Kassenbons wird zu einem bearbeitbaren Word-Dokument">

</td>
<td width="50%" valign="top">

**Funktioniert offline**<br>
<sub>Schalte das WLAN aus: Alles wird weiter konvertiert, weil nie etwas hochgeladen wird.</sub>

<img src="docs/media/offline.webp" width="100%" alt="WLAN über die Menüleiste ausschalten">

</td>
</tr>
</table>

<br>

<a id="features"></a>

## Funktionen

| | Funktion | Was sie tut | Läuft auf |
|---|---|---|---|
| 🗜️ | [**Komprimierungsstufen**](#compress-levels) | Fotos, PDFs, Word/Excel/PowerPoint, OpenDocument, EPUB, GIFs, Videos und Aufnahmen, vier Stufen, Größe vor dem Ablegen sichtbar | macOS · Windows *(Linux: Vorgaben im Tray)* |
| 🎙️ | [**Transcribe**](#transcribe) | Aufnahmen und Videos → SRT/VTT/ASS-Untertitel, LRC-Songtexte oder TXT-, Word-, Markdown-Transkripte, 99 Sprachen; Untertiteldateien zwischen Formaten umgewandelt | macOS · Windows · Linux |
| 🗂️ | [**Archive**](#archives) | Dateien und Ordner → ZIP, 7Z, TAR.GZ, TAR.XZ, TAR.ZST, TAR.BZ2; ZIP, 7Z, RAR, TAR, GZ, ISO und mehr entpacken; ein Archivformat in ein anderes umwandeln | macOS · Windows · Linux |
| 🔤 | [**Schriften**](#fonts) | TTF/OTF ⇄ WOFF ⇄ WOFF2, alle Tabellen bleiben erhalten | macOS · Windows · Linux |
| 🔍 | [**AI Upscale**](#ai-upscale) | Fotos 2× oder 4× mit echter Textur und Gesichtern in HD, in ihren eigenen Farben; Dokumente und Screenshots mit scharf neu gesetztem Text; Schwarzweißfotos eingefärbt | macOS · Windows · Linux |
| ✦ | [**AI Summary**](#ai-summary) | Jedes Dokument und jede Aufnahme erklärt: Schlagzeile, Kernpunkte, Zahlen, Aufgaben; stell Fragen dazu | macOS 26 mit Apple Intelligence |
| 📄 | [**Office**](#office-word-excel-powerpoint) | Word ⇄ PDF, Excel → PDF, PowerPoint ⇄ PDF/Word/Bilder, alles → Folien | macOS · Windows · Linux |
| 🔤 | [**WORD OCR**](#office-word-excel-powerpoint) | Scans und Fotos von Dokumenten → bearbeitbares Word | macOS · Windows |
| 🎨 | [**Photo Editor**](#photo-editor) | Ein Foto neben dem Kreis anpassen, Looks, zuschneiden, drehen, spiegeln und skalieren, in voller Auflösung gespeichert | macOS · Windows · Linux |
| 🖼️ | [**Fotos**](#photos) | 20 Bildformate, darunter HEIC, AVIF, JPEG XL, EXR, RAW; Hintergrund entfernen, transformieren, quadratisch, GIF, ICO/ICNS | macOS · Windows · Linux |
| 🎬 | [**Video und Audio**](#video--audio) | MP4, MOV, WEBM, MKV, AVI, FLV, GIF-Clips; stummschalten, Ton extrahieren, 1080p/720p; 11 Audioformate | macOS · Windows · Linux *(teils mit `ffmpeg`)* |
| 🧩 | [**Ring Workshop**](#make-it-yours) | Ringe umsortieren, eigene bauen, Arbeitsprofile wechseln | macOS · Windows · Linux |

<a id="compress-levels"></a>

### Komprimierungsstufen

Halte beim Ziehen <kbd>⌥ Option</kbd> (macOS) oder <kbd>Alt</kbd> (Windows) gedrückt. Der Ring zeigt vier Komprimierungsstufen, **Light · Balanced · Strong · Extreme**, neben den Größenvorgaben **50% · 1080p · 720p · Original**. Zeig auf eine Stufe, und der Kreis sagt dir **vor dem Ablegen**, was daraus wird, zum Beispiel `4.2 MB → 610 KB` und `−85% · Fine detail softens · max 1920 px`; auch jedes Stufensegment zeigt seine geschätzte Größe. Die Stufen lassen sich im **Ring Workshop** (Kategorie *Compress*) auch auf jeden Ring legen, wo sie ihre Größe genauso zeigen, ganz ohne Taste.

| Stufe | Fotos | PDFs *(Bilder darin; Text bleibt scharf und markierbar)* | Word, Excel, PowerPoint, OpenDocument *(Bilder darin, in ihrer angezeigten Größe)* | EPUB | Animierte GIFs | Videos (MP4) | Aufnahmen (M4A) |
|---|---|---|---|---|---|---|---|
| **Light** | Sieht gleich aus | Bilder mit 200 dpi | Bilder mit 200 dpi | Bilder bis 2400 px | Alle Frames, exakte Farben | Sieht gleich aus, bis 1080p | 160 kbps |
| **Balanced** | Kaum zu unterscheiden | Bilder mit 150 dpi | Bilder mit 150 dpi | Bilder bis 1800 px | Weniger Farben | Etwas weicher, bis 1080p | 128 kbps |
| **Strong** | Feine Details werden weicher, max. 1920 px | Bilder mit 110 dpi | Bilder mit 110 dpi | Bilder bis 1400 px | Max. 480 px | Weicher, 720p | 96 kbps |
| **Extreme** | Sichtbar weich, max. 1280 px | Bilder mit 72 dpi | Bilder mit 72 dpi | Bilder bis 1000 px | Halbe Frames, max. 320 px | Blockig in Bewegung, 480p | 48 kbps mono |

- **Dokumente bleiben Dokumente**: Eine `.docx` kommt als `.docx` zurück, mit unverändertem Text, Formatvorlagen, Formeln, Diagrammen, Makros und Layout. Wie bei Words eigenem *Compress Pictures* wird jedes Bild auf die Auflösung der Stufe in der Größe skaliert, in der es im Dokument erscheint (Zuschnitte inklusive), als PNG eingefügte Fotos werden ab Balanced zu JPEG (Screenshots und transparente Bilder bleiben PNG), und Videos und Aufnahmen in Präsentationen erhalten die Bitrate der Stufe. Funktioniert mit DOCX, XLSX, PPTX (und ihren Makro- und Vorlagenvarianten), ODT, ODS, ODP, ODG und EPUB. Signierte Dokumente bleiben unberührt, da jede Änderung die Signatur brechen würde; alte `.doc`-, `.xls`- und `.ppt`-Dateien müssen zuerst im neuen Format gespeichert werden.
- **GIFs bleiben animiert**: Frames speichern nur, was sich geändert hat, mit einer gemeinsamen Palette, wenn das kleiner ist.
- **Camera RAW, PSD und JPEG 2000** werden auf jeder Stufe zu JPG, unter macOS und Windows (`CR2 → JPG`).
- **Gemessen, nicht geraten**: Fotos, PDFs, Dokumente und GIFs werden im Speicher komprimiert, um ihre Größe zu ermitteln; Videos und Aufnahmen (auch in Präsentationen) werden aus ihrer Länge berechnet (`≈`, auf etwa 5 % genau für Videos auf einem Mac).
- **Nie größer als das Original**: Eine Datei, die nicht kleiner werden kann, wird kopiert und als „Already compact“ markiert. Ergebnisse werden neben dem Original als `name_compressed.ext` gespeichert.
- **Dein Format, wo es hilft**: JPG, WebP, AVIF und HEIC bleiben in ihrem Format; PNG und TIFF bleiben bei Light verlustfrei und werden ab Balanced zu JPG (WebP bei Transparenz), und flipfile sagt es dir (`PNG → JPG`).
- **Eingebaut unter macOS und Windows**: Videos und Aufnahmen werden mit `ffmpeg` neu kodiert, wenn es installiert ist, sonst mit AVFoundation unter macOS (Hardware-Encoder, ein 47-s-Video in 1080p in 2–8 s) oder Media Foundation unter Windows; unter Linux brauchen sie `ffmpeg`. Hochformatvideos bleiben im Hochformat.
- **Eine Sprechblase fasst zusammen**: Nach dem Ablegen siehst du Größen, die Ersparnis, die **Vorteile** (gesparter Platz, welche Upload- und Anhanglimits jetzt passen) und die **Nachteile**, mit einer Schaltfläche, um das Ergebnis zu zeigen.

> Unter Windows bedeutet Alt beim Ziehen aus dem Datei-Explorer normalerweise „Verknüpfung erstellen“; flipfile liest die gezogenen Dateien immer nur und verschiebt, verknüpft oder verändert die Originale nie. Linux hat keinen Option/Alt-Ring (Wayland lässt keine App eine Taste lesen, die gedrückt wird, während eine andere App den Fokus hat): Leg die Stufen stattdessen im Ring Workshop auf einen Ring.

<a id="transcribe"></a>

### Transcribe

Leg eine Vorlesung, ein Meeting, eine WhatsApp-Sprachnachricht oder ein Video auf **Music → Transcribe** (oder **Video → Tools → Subtitles**), und flipfile schreibt auf, was gesagt wird, in der Sprache, in der es gesagt wurde.

- **Untertitel**: **SRT**, **VTT** oder **ASS**, benannt nach dem Video (`lecture.mp4` → `lecture.srt`), damit Player sie sofort finden. Ein Untertitel pro Satz, lange Sätze nach einem Komma geteilt, nie mehr als zwei Zeilen und sieben Sekunden.
- **Synchronisierte Songtexte**: **LRC** für Musikplayer, eine Zeile pro Satz (`song.mp3` → `song.lrc`).
- **Auch Untertiteldateien**: Leg eine `.srt`-, `.vtt`-, `.ass`-, `.ssa`-, `.lrc`- oder YouTube-`.sbv`-Datei auf denselben Ring, und sie wird umgewandelt statt transkribiert, mit Zeilenumbrüchen und Kursivschrift. UTF-8, UTF-16 und alte Windows-Kodierungen werden gelesen.
- **Transkripte**: **TXT**, **Word** oder **Markdown**, in kurzen Absätzen mit einem Zeitstempel, der höchstens etwa eine Drittelsekunde vom ersten Wort jedes Absatzes abweicht (`meeting_transcript.docx`).
- **Nur die Sprache**: Stille, Musik und Geräusche werden zuerst herausgeschnitten (Silero VAD), sodass eine stille Minute oder ein Lied nie zu erfundenen Sätzen wird.
- **Jede Aufnahme**: MP3, M4A, WAV, FLAC, OGG und Opus-Sprachnachrichten, AIFF, CAF und der Ton von MP4, MOV, MKV und WebM, von flipfile selbst gelesen; andere Formate über das System oder `ffmpeg`. Bis zu 5 Stunden.
- **99 Sprachen**, automatisch erkannt (Indonesisch, Englisch, Javanisch, Malaiisch, Japanisch, …). Es schreibt, was es hört, sodass Namen und Fachbegriffe nach Gehör geschrieben sein können.
- **Dann das Wesentliche**: Auf einem Mac mit Apple Intelligence legst du die Aufnahme auf **AI ✦**, um sie in einem Schritt transkribieren und zusammenfassen zu lassen.
- **Privat und schnell**: Das `small`-Modell von OpenAIs [Whisper](https://github.com/openai/whisper) (etwa 190 MB, Teil von flipfile) läuft über [whisper.cpp](https://github.com/ggml-org/whisper.cpp): auf der GPU bei Apple Silicon, sonst auf dem Prozessor. Der Kreis zeigt, wie weit es ist.

<sub>macOS 13 Ventura oder neuer, Windows 10 oder neuer, Linux (x86-64-Prozessoren brauchen AVX2, ab 2013).</sub>

<a id="ai-upscale"></a>

### AI Upscale

Leg ein Bild auf **Upscale** (*Photo → Tools*) und wähle, was es ist. Fotos und Schrift brauchen Gegensätzliches: Ein Foto will, dass Details gezeichnet werden, Schrift will, dass kein Buchstabe erfunden wird. Darum gibt es drei:

- **Photo 2× · 4×**: Ein Foto wird größer *und* besser, in seinen eigenen Farben.
  - **Seine eigenen Farben, etwas frischer**: Die Farben bleiben die des Fotos; matte Farben bekommen etwas mehr Leben und das Bild etwas mehr Klarheit, nie einen anderen Farbton.
  - **Scharf und natürlich aus der Nähe**: [Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN) x4plus gemischt mit [4xNomos8kSC](https://github.com/Phhofm/models/releases/tag/4xNomos8kSC) (x4plus, weiter auf echten Fotos trainiert): Blätter, Stoff und Haut bleiben scharf und sehen beim Hineinzoomen noch wie ein Foto aus, JPEG-Artefakte werden entfernt und leicht unscharfe Fotos geschärft.
  - **Gesichter in HD**: Jedes Gesicht wird gefunden (Vision auf dem Mac, sonst [YuNet](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet)) und von [4xFaceUpSharpLDAT](https://github.com/Phhofm/models/releases/tag/4xFaceUpDAT_Series) gezeichnet: scharfe Augen, Wimpern, Brauen, Haare und Haut, während Brillen, Schmuck und Gesichtszüge bleiben, wie sie sind. Kleine oder beschädigte Gesichter werden zuerst von [RestoreFormer++](https://github.com/wzhouxiff/RestoreFormerPlusPlus) wiederhergestellt.
- **Text 2× · 4×**: Dokumente, Screenshots, Chats und Plakate. Die Schrift wird gelesen (Vision auf dem Mac, die eigene OCR von Windows) und jedes sicher gelesene Wort wird **neu gesetzt**, scharf, in der nächstliegenden Schrift, Größe, Stärke und Tintenfarbe, auf dem eigenen Hintergrund des Bildes (eine blaue Tabellenzeile bleibt blau). JPEG-Sprenkel werden zuerst entfernt ([FBCNN](https://github.com/jiaxi-jiang/FBCNN)); Formen und Linien werden originalgetreu vergrößert. Ein Wort wird nur neu gesetzt, wenn zwei Lesungen übereinstimmen und es ein echtes Wort ist (oder eine Zahl, ein Datum, eine Adresse); unsichere Wörter, gestaltete Schrift und sehr kleiner Text behalten ihre eigenen Pixel, geschärft. Nie wird ein Wort erfunden.
- **Plain 2× · 4×**: Nur größer, mit Textur und Gesichtern, die Farben genau wie sie sind.

Um ein Schwarzweiß- oder Sepiafoto einzufärben, leg es auf **Colorize** (*Photo → Tools*): [DDColor](https://github.com/piddnad/DDColor) fügt die Farben hinzu, und das Foto behält sein eigenes Licht, seine Schatten und Details. Ein Foto, das schon farbig ist, bleibt unverändert.

Gleiches Format wie das Original (`photo_2x.jpg` bleibt JPG, `logo_4x.png` behält seine Transparenz), Ergebnisse bis **200 MP**. Es läuft auf deiner Hardware: Neural Engine und GPU auf einem Mac, jede DirectX-12-GPU unter Windows (DirectML), der Prozessor unter Linux.

Upscale Photo zeichnet glaubwürdige Details, statt wiederherzustellen, was die Kamera nie aufgenommen hat; Upscale Text setzt Wörter neu, die Schrift ist also die nächstliegende freie oder System-Schrift, nicht immer das Original.

<sub>Upscale Text setzt Wörter unter macOS und Windows neu; unter Linux (noch ohne System-OCR) wird Schrift originalgetreu vergrößert und gesäubert.</sub>

<a id="ai-summary"></a>

### AI Summary

Keine Zeit für einen 40-seitigen Bericht? Leg ihn in der Lobby auf **AI ✦**. Neben dem Kreis öffnet sich ein Glaspanel, und **Apple Intelligence** erklärt ihn, während du zusiehst: welche Art Dokument es ist, eine Schlagzeile, das Eine, das man wissen muss, Kernpunkte, Kennzahlen (Beträge, Daten, Fristen), Aufgaben mit wer und wann, und seine Themen.

- **Jedes Dokument**: PDF, Word, PowerPoint, Excel, Markdown, Webseiten, E-Books, Scans und Fotos von Text sowie Aufnahmen und Videos (zuerst transkribiert).
- **Auch lange**: Teil für Teil gelesen, mit laufend angezeigten Notizen; ein Buch wird zuerst auf seine aussagekräftigsten Passagen verdichtet.
- **Frag einfach**: Tipp eine Frage ein oder tippe auf eine vorgeschlagene, und erhalte eine Antwort aus dem Dokument selbst (oder ein schlichtes „Das steht nicht im Dokument“).
- **Deine Sprache**: in der Sprache des Dokuments geschrieben; ein Klick übersetzt es in die Sprache deines Macs und zurück.
- **Behalten**: kopieren (`⌘C`) oder neben dem Original als `name_summary.md` speichern (`⌘S`).

<sub>Braucht einen Mac mit Apple Silicon, macOS 26 oder neuer und eingeschalteter Apple Intelligence. Anderswo gibt es das Segment einfach nicht.</sub>

<a id="office-word-excel-powerpoint"></a>

### Office: Word, Excel, PowerPoint

<img align="right" src="docs/media/excel-to-pdf.webp" width="44%" alt="Eine von flipfile aus Excel gedruckte Gewinn- und Verlustrechnung mit Rupiah-Buchhaltungsformaten und doppelt unterstrichener Summe">

- **Word → PDF** mit Seitenumbrüchen wie in Word, **PDF → Word** zum Bearbeiten (echte Tabellen, Spalten, Kopf- und Fußzeilen, automatische Seitenzahlen).
- **Excel → PDF** so, wie Excel druckt: Seiteneinrichtung, wiederholte Titelzeilen, verbundene Zellen, Logos und **Zahlen genau so, wie Excel sie zeigt**, einschließlich Buchhaltungs- und Rupiah-Formaten, mit den Trennzeichen deiner Region.
- **PowerPoint → PDF / Bilder / Word-Handout** mit Sprechernotizen, und **alles → PowerPoint**: PDFs, Fotos, Dokumente und Tabellen werden zu Folien.
- **PDFs zusammenführen**: Leg mehrere PDFs (und wenn du willst Fotos) auf **PDF**, und sie werden zu einem PDF, in der Reihenfolge, in der du sie abgelegt hast. Seiten werden unverändert kopiert, Text bleibt also Text; Fotos bekommen Seiten in der Größe der Dokumente um sie herum.
- **WORD OCR**: Scans und Fotos von Dokumenten werden zu bearbeitbarem Word, gelesen von der Texterkennung deines Computers, mit dem Scan hinter dem Text, damit Stempel und Unterschriften erhalten bleiben.
- **Dokumente und Daten**: Markdown, TXT, HTML, RTF, EPUB, ODT; Excel, CSV, TSV, JSON, YAML, XML, SQL und Markdown-Tabellen, in jede Richtung.
- **PDF-Werkzeuge** (Office → PDF): **Split** jede Seite in ein eigenes PDF, **Rotate** alle Seiten um eine Vierteldrehung (sonst ändert sich nichts an der Datei), die **Images** darin herausziehen (Fotos kommen als genau das im PDF gespeicherte JPEG heraus, ein Logo auf jeder Seite nur einmal) und **Unlock** für ein PDF, das sich frei öffnen lässt, aber Drucken oder Kopieren verbietet. PDFs, die zum Öffnen ein Passwort brauchen, bleiben gesperrt. Mehrere auf **PDF** abgelegte PDFs werden zusammengeführt, mit ihren ausfüllbaren Formularen und Lesezeichen.
- **Searchable** (Office → PDF): Ein gescanntes PDF oder das Foto eines Dokuments wird zu einem PDF, dessen Text sich durchsuchen, markieren und kopieren lässt. Jedes Wort wird von der Texterkennung deines Computers erkannt und unsichtbar über den Scan geschrieben, die Seite sieht also genau so aus wie vorher *(macOS und Windows)*.
- **Numbers** und **Watermark** (Office → PDF): jede Seite unten nummeriert, oder deine eigenen Worte („CONFIDENTIAL“, „DRAFT“) quer über jede Seite, hell und durchscheinend. Beide stehen auch auf gedrehten Seiten aufrecht.
- **Pages** (Office → PDF): Die Seiten eines PDFs öffnen sich in einer Karte neben dem Kreis; zieh sie in eine andere Reihenfolge, dreh sie oder lass einige weg, und speichere ein neues PDF neben dem Original. Jede Seite bleibt, wie sie ist, mit Text, Links und Formularfeldern.

Microsoft Office oder LibreOffice werden verwendet, wenn sie installiert sind; sonst übernimmt flipfiles eigene Engine (auf Basis von [Typst](https://typst.app) und PDFium). **So oder so musst du nichts installieren.** [Details zur Engine (englisch) ↓](README.md#office-in-detail)

<br clear="right">

<a id="photos"></a>

### Fotos

- **20 Formate** lesen und schreiben: JPG, PNG, WebP, HEIC, AVIF, JPEG XL, TIFF, BMP, GIF, ICO, ICNS, TGA, EXR, HDR, QOI, PPM, SVG; PSD, JPEG 2000 und Camera RAW lesen.
- **Remove BG** *(macOS 14+)*: das Motiv von macOS Vision offline als transparentes PNG freigestellt.
- **Auf eine Zielgröße komprimieren** (1 MB · 500 KB · 200 KB · 100 KB) oder **verlustfrei**, **transformieren** (drehen, spiegeln, Graustufen), **Square 1:1** (Weiß hinter JPG/BMP, sonst transparent), **animiertes GIF** aus mehreren Fotos, **Slides** aus Fotos, **Clean EXIF** (GPS- und Kameradaten entfernt, verlustfrei bei JPG und PNG).
- **Animationen bleiben animiert**: Ein animiertes GIF, WebP oder PNG, das in GIF, WEBP oder PNG umgewandelt wird, behält jeden Frame und sein Timing (ein animiertes GIF als WebP ist meist nur ein Bruchteil so groß; PNG wird zu APNG).
- **Farben bleiben richtig**: Display-P3-Fotos (iPhone, Mac-Screenshots) werden nach sRGB umgewandelt, damit sie überall gleich aussehen.

<a id="photo-editor"></a>

### Photo Editor

Leg ein Foto auf **Edit** (Ring *Photo*), und es öffnet sich in einer Karte neben dem Kreis.

- **Adjust**: Helligkeit, Kontrast, Sättigung und Wärme, jeweils auf einer Spur, die zeigt, was sie bewirkt. Doppelklick auf einen Regler setzt ihn zurück.
- **Looks**: Vivid, Bright, Warm, Cool, Dramatic, Fade, Mono und Noir, jeweils als Vorschau auf deinem Foto. Ein Look stellt die Regler ein, du kannst ihn also feinjustieren.
- **Crop & Rotate**: Zieh an den Ecken oder fixiere ein Seitenverhältnis (Square, 4:5, 3:4, 2:3, 9:16, 4:3, 3:2, 16:9, das des Originals); drehen und spiegeln, und der Zuschnitt folgt.
- **Resize**: eine exakte Breite oder Höhe, 75 / 50 / 25 % oder die längste Seite (3840 · 2560 · 1920 · 1280 · 1080 px). Das Foto schrumpft auf dem Bildschirm, um seine neue Größe zu zeigen, und wird nie vergrößert.
- **Undo / redo** (<kbd>⌘ Z</kbd> / <kbd>⇧ ⌘ Z</kbd>, unter Windows und Linux <kbd>Ctrl Z</kbd> / <kbd>Ctrl Y</kbd>), halte <kbd>\\</kbd> oder **Hold to compare**, um es ohne Anpassungen zu sehen, **Cancel** fragt nach, bevor Änderungen verworfen werden.
- **Save** schreibt `photo_edited.jpg` neben das Original, in voller Auflösung und im eigenen Format (HEIC, PNG mit Transparenz, WebP...; Camera RAW und PSD werden zu JPG); der Kreis zeigt **Saved**, ein Klick zeigt die Datei. <kbd>⌘ S</kbd> / <kbd>Ctrl S</kbd> speichert, und du bearbeitest weiter.
- **S · M · L** und der Eckgriff bestimmen die Größe des Editors, und die Größe wird gemerkt.

Die Vorschau wird mit derselben Arithmetik berechnet wie das gespeicherte Foto: Was du siehst, ist, was du bekommst.

<a id="video--audio"></a>

### Video und Audio

- **Video**: MP4, MOV, WEBM, MKV, AVI, FLV und **GIF-Clips**; **Mute**, **Ton extrahieren**, **1080p / 720p**, **Compress**, **Subtitles**.
- **Audio**: MP3, WAV, M4A (AAC), FLAC, OGG, AIFF, OPUS, AAC, CAF, ALAC, WMA; leg ein Video auf ein beliebiges Audioformat, um seine Tonspur herauszuholen.
- **Eingebaut, wo das System es erlaubt**: `ffmpeg` wird verwendet, wenn vorhanden (alle Formate und Werkzeuge). Ohne es konvertiert macOS WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF, MP4 und MOV und erledigt Mute, 1080p, 720p und Compress selbst; Windows erledigt MP4, Mute, 1080p, 720p und Compress. Andere Audiokonvertierungen unter Windows sowie Video und Audio unter Linux brauchen `ffmpeg`.

<a id="archives"></a>

### Archive

Leg Dateien oder ganze Ordner in der Lobby auf **Files**.

- **Packen**: **ZIP**, **7Z**, **TAR.GZ** und unter **More** TAR, TAR.XZ, TAR.ZST und TAR.BZ2. Alles Abgelegte kommt in ein Archiv daneben: `Photos.zip` für einen Ordner, `report.zip` für eine Datei, `Archive.zip` für mehrere. Ordner behalten ihre Struktur, Änderungszeiten, Berechtigungen und Links; `.DS_Store` und `Thumbs.db` werden weggelassen. ZIP komprimiert jede Datei auf einem eigenen Kern und speichert Fotos, Videos und andere bereits komprimierte Dateien unverändert; 7Z nutzt LZMA2 auf allen Kernen.
- **Entpacken**: ZIP (einschließlich Deflate64, BZip2, LZMA, XZ, Zstandard), 7Z, TAR, TAR.GZ, TAR.XZ, TAR.ZST, TAR.BZ2, TAR.LZ und einzelne `.gz`-, `.xz`-, `.zst`-, `.bz2`-Dateien, von flipfile selbst gelesen. RAR, ISO, CAB, XAR, CPIO und DEB werden mit dem Archivprogramm geöffnet, das das System schon hat (macOS, und Windows 11 für RAR). Ein Archiv mit nur einer Datei oder einem Ordner gibt dir genau diese Datei oder diesen Ordner; sonst einen Ordner mit dem Namen des Archivs.
- **Umwandeln**: Leg ein Archiv auf ein anderes Archivformat, und es wird mit demselben Inhalt umgewandelt (`photos.rar` → `photos.zip`).
- **Passwörter**: **ZIP · password** (auf dem Files-Ring) und **7Z · password** (unter More) verschlüsseln das Abgelegte mit AES-256; 7Z verbirgt auch die Dateinamen. flipfile fragt das Passwort zweimal ab und speichert es nie. Ein dort abgelegtes Archiv bekommt eine verschlüsselte Kopie (`photos_locked.zip`). **Extract** fragt nach dem Passwort eines verschlüsselten ZIP oder 7Z und fragt erneut, wenn es falsch war. Empfänger öffnen AES-ZIPs mit flipfile, 7-Zip, WinRAR oder Keka; die in macOS und ältere Windows-Versionen eingebauten Entpacker lesen nur das alte ZipCrypto-Verfahren.
- **Sicher bei jedem Download**: Nichts wird außerhalb des Zielordners geschrieben (kein „Zip Slip“), Links, die nach außen zeigen, werden verworfen, ein Archiv, das die Festplatte füllen würde, wird gestoppt, und bei einem Fehler bleibt nichts halb Entpacktes zurück. Passwortgeschützte Archive werden als solche gemeldet.

<a id="fonts"></a>

### Schriften

**Files → Fonts** macht aus einer Desktop-Schrift eine Webschrift und zurück: **WOFF2** (am kleinsten, für Websites), **WOFF** oder **TTF/OTF** zum Installieren. TrueType-Konturen werden so umgeschrieben, wie WOFF2 es vorsieht (dieselbe Transformation wie Googles Encoder), sodass eine 400-KB-TTF typischerweise etwa 140 KB groß wird. Jede Tabelle kommt unverändert zurück, Hinting, Kerning, variable Achsen und Farbglyphen bleiben also erhalten. Das Desktop-Format richtet sich nach den Konturen der Schrift: TrueType ergibt `.ttf`, PostScript (CFF) ergibt `.otf`. Schriftsammlungen (`.ttc`) werden nicht umgewandelt.

<a id="make-it-yours"></a>

### Mach es zu deinem

- **Ring Workshop** (<kbd>⌘ ,</kbd> / <kbd>Ctrl ,</kbd>): Sortiere jeden Ring um oder wechsle zu einem **Direct Ring** mit 3–10 Plätzen, der sich sofort öffnet. Eingebaute Profile (*Designer & Web*, *Developer & Data*, *Office & Docs*, *Creator & Media*) und deine eigenen.
- **Füge** ein Bild oder kopierte Dateien mit <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd> ein; **zeige oder verstecke** flipfile von überall mit <kbd>⌘ ⇧ K</kbd> / <kbd>Ctrl ⇧ K</kbd>.
- **Menüleiste / Tray**: **Keep on Top** (der Kreis bleibt über anderen Fenstern), **Show in Dock** (macOS), letzte Konvertierungen, **Undo** (Ergebnisse wandern in den Papierkorb und lassen sich wiederherstellen), Standardgröße und -qualität.
- **Updates mit einem Klick**, signiert und geprüft, direkt aus der App.
- **Natives Glas**: klares Liquid Glass unter macOS 26, mit Farbthemen im Ring Workshop; unter Windows und Linux ein fast deckender Kreis, damit seine Beschriftungen über jedem Fenster lesbar bleiben.

<br>

<a id="download"></a>

## Download

Hol dir die neueste Version unter **[Releases](https://github.com/wcksnrdn/flipfile/releases/latest)** (etwa 600 MB, unter Linux bis 700 MB: Den Großteil machen die KI-Modelle zum Hochskalieren, Einfärben und Transkribieren aus).

| Dein Computer | Installation |
|---|---|
| **macOS** (Apple Silicon & Intel) | `brew install wcksnrdn/tap/flipfile` |
| **Windows** 10 / 11 | `winget install wcksnrdn.flipfile` · oder `flipfile_x.y.z_x64-setup.exe` |
| Mac mit Apple Silicon (M1–M4) | `flipfile_x.y.z_aarch64.dmg` |
| Mac mit Intel | `flipfile_x.y.z_x64.dmg` |
| **Linux** | Debian/Ubuntu `.deb` · Fedora `.rpm` · jede Distribution `.AppImage` |

Oder in einer Zeile:

```bash
# macOS & Linux
curl -fsSL https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.sh | sh
```

```powershell
# Windows 10 / 11 (PowerShell)
irm https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.ps1 | iex
```

<details>
<summary><b>Erster Start: „can't be verified“ oder „Windows protected your PC“</b></summary>

flipfile ist noch nicht von Apple notarisiert und nicht für Windows signiert (dafür braucht es kostenpflichtige Zertifikate), daher braucht der erste Start einen zusätzlichen Klick:

- **macOS**: Öffne flipfile, klicke auf **Done**, geh dann zu **System Settings → Privacy & Security** und klicke auf **Open Anyway**. Nur einmal.
- **Windows**: Klicke auf **More info → Run anyway**.
- **Linux**: `sudo apt install ./flipfile_*.deb`, `sudo dnf install ./flipfile-*.rpm`, oder das AppImage mit `chmod +x` ausführbar machen und starten.

</details>

<details>
<summary><b>Prüfe deinen Download</b></summary>

Die Warnung oben bedeutet nur, dass es noch kein kostenpflichtiges Zertifikat gibt, nicht, dass etwas beanstandet wurde. Du kannst die Datei selbst prüfen:

- **Herkunftsnachweis**: Jedes Installationsprogramm wird von GitHub Actions aus dem getaggten Commit gebaut und trägt eine signierte Bescheinigung. `gh attestation verify flipfile_x.y.z_aarch64.dmg --repo wcksnrdn/flipfile` zeigt den Workflow und den Commit, die es erstellt haben, und schlägt fehl, wenn die Datei verändert wurde.
- **Prüfsummen**: Vergleiche mit `SHA256SUMS.txt` auf der Release-Seite per `shasum -a 256 -c SHA256SUMS.txt --ignore-missing` (Windows: `certutil -hashfile <file> SHA256`).
- **Offline-Test**: Schalte das WLAN aus; jede Funktion läuft weiter.

Details in [SECURITY.md](SECURITY.md#verify-your-download) (englisch).

</details>

<br>

<a id="how-to-use"></a>

## Bedienung

1. **Zieh** Dateien auf den Glaskreis. Um ihn herum öffnet sich die **Lobby**: **Photo · Office · Video · Music · Files** (und **AI ✦** auf Macs mit Apple Intelligence).
2. **Zeig** in einen Raum, um ihn zu betreten, dann auf ein Format oder Werkzeug. Jedes **Back ‹**-Segment liegt genau dort, wo du hereingekommen bist, zurück geht es also mit einer kleinen Bewegung.
3. **Loslassen.** Das Ergebnis erscheint neben dem Original. Klick auf den Kreis, um es zu zeigen.

Halte beim Ziehen <kbd>⌥ Option</kbd> / <kbd>Alt</kbd> gedrückt, um stattdessen die **Komprimierungsstufen** und Größenvorgaben zu sehen.

<details>
<summary><b>Jeder Ring, Segment für Segment</b></summary>

| Ring | Segmente |
|---|---|
| **Lobby** | **Photo** · **Office** · **Video** · **Music** · **Files** · **AI ✦** *(Zusammenfassung, macOS)* |
| **Photo** | JPG · PNG · WEBP · HEIC · PDF · **Edit** *(Photo Editor)* · **Formats •••** · **Tools ✦** · Back ‹ |
| **Photo → Formats** | AVIF · TIFF · GIF · BMP · ICO *(mehrfach)* · ICNS *(macOS)* · **Pro / 3D •••** · Back ‹ |
| **Photo → Formats → Pro / 3D** | JPEG · TGA *(Spiele)* · EXR *(32f HDR)* · HDR *(RGBE)* · QOI *(schnell)* · JXL *(verlustfrei)* · PPM *(netpbm)* · SVG *(eingebettet)* · Back ‹ |
| **Photo → Tools** | **Compress** *(Zielgröße)* · **Remove BG** *(macOS)* · **Upscale** *(Photo · Text · Plain, 2× / 4×)* · **Colorize** *(S/W)* · **Transform** · **Square 1:1** · **GIF anim** · **Slides** *(pptx)* · **Clean EXIF** · Back ‹ |
| **Photo → Tools → Compress** | Auto · 1 MB max · 500 KB max · 200 KB max · 100 KB max · Lossless · Back ‹ |
| **Photo → Tools → Transform** | Rotate 90° › · Rotate ‹ 90° · Rotate 180° · Flip horiz · Flip vert · B&W gray · Back ‹ |
| **Office** | PDF · WORD *(docx)* · **WORD OCR** · EXCEL *(xlsx)* · **SLIDES** *(pptx)* · CSV · **Docs •••** · **Data •••** · **PDF Tools ✦** · Back ‹ |
| **Office → Docs** | MD · TXT · HTML · RTF · EPUB · ODT · Back ‹ |
| **Office → Data** | JSON · TSV · YAML · XML · SQL *(insert)* · MD *(Tabelle)* · Back ‹ |
| **Office → PDF Tools** | Split *(Seiten)* · Rotate *(90° ›)* · Images *(extrahieren)* · Unlock *(ohne Sperren)* · Searchable *(OCR)* · Numbers · Watermark · Pages *(anordnen)* · Back ‹ |
| **Video** | MP4 · MOV · WEBM · MKV · AVI · **GIF** *(Clip)* · **Tools ✦** · Back ‹ |
| **Video → Tools** | **Compress** · **Mute** · **Audio** *(extrahieren)* · **1080p** · **720p** · FLV · **Subtitles ✦** · Back ‹ |
| **Music** | MP3 · WAV · M4A *(AAC)* · FLAC · OGG · **More •••** · **Transcribe ✦** · Back ‹ |
| **Music → More** | AIFF · OPUS · AAC · CAF · ALAC *(verlustfrei)* · WMA · Back ‹ |
| **Transcribe** / **Subtitles** | SRT *(Untertitel)* · VTT *(Web-Untertitel)* · LRC *(Songtexte)* · ASS *(gestaltet)* · TXT *(Transkript)* · WORD *(Transkript)* · MD *(Notizen)* · Back ‹ |
| **Files** | ZIP · 7Z *(am kleinsten)* · TAR.GZ · **Extract** *(entpacken)* · ZIP *(Passwort)* · **More •••** · **Fonts** · Back ‹ |
| **Files → More** | TAR *(ungepackt)* · TAR.XZ *(klein)* · TAR.ZST *(schnell)* · TAR.BZ2 · 7Z *(Passwort)* · Back ‹ |
| **Files → Fonts** | TTF/OTF *(Desktop)* · WOFF *(Web)* · WOFF2 *(Web, klein)* · Back ‹ |
| **⌥ / Alt-Ring** | **Light** · **Balanced** · **Strong** · **Extreme** · 50% · 1080p · 720p · Original |

Der Ring wechselt nur, wenn du ein Segment *betrittst*, er springt also nie hin und her, solange du stillhältst.

</details>

<details>
<summary><b>Tastaturkürzel</b></summary>

| Kürzel | Aktion |
|---|---|
| <kbd>⌘ ⇧ K</kbd> / <kbd>Ctrl ⇧ K</kbd> | flipfile von überall zeigen / verstecken |
| <kbd>⌘ ,</kbd> / <kbd>Ctrl ,</kbd> | Ring Workshop öffnen / schließen |
| <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd> | Ein Bild oder kopierte Dateien einfügen |
| <kbd>⌥ Option</kbd> / <kbd>Alt</kbd> *(beim Ziehen halten)* | Komprimierungsstufen (mit ihrer Größe) und Größenvorgaben |
| <kbd>Esc</kbd> | Einfügen abbrechen, Ring Workshop schließen oder Photo Editor abbrechen |
| <kbd>⌘ Q</kbd> / <kbd>Ctrl Q</kbd> | Beenden |

</details>

<details>
<summary><b>Einfügen, Ergebnisse, der Tray und Standardgrößen</b></summary>

**Einfügen**: Klick auf den Kreis, drück <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd>, zeig auf ein Format und **klicke**. Ein kopiertes Bild wird in **Downloads** als `Clipboard 2026-10-20 at 14.03.12.png` gespeichert; kopierte Dateien werden neben den Originalen konvertiert, genau wie beim Ablegen. <kbd>Esc</kbd> oder ein Klick in die Mitte bricht ab.

**Nach einer Konvertierung**: Klick innerhalb weniger Sekunden auf den Kreis, um das Ergebnis zu zeigen; halte den Kreis gedrückt und zieh ihn, um ihn irgendwohin zu verschieben. Eine Sprechblase neben dem Kreis erklärt Fehler Datei für Datei und was eine Komprimierung gebracht und gekostet hat.

**Menüleiste / Tray**

| Eintrag | Was er tut |
|---|---|
| Show / Hide flipfile | Holt das Fenster nach vorn oder versteckt es |
| Keep on Top | Der Kreis bleibt über anderen Fenstern |
| Show in Dock | *(macOS)* Häkchen entfernen, damit flipfile nur in der Menüleiste bleibt, nicht im Dock und in Cmd+Tab |
| Ring Workshop… | Ringe, Arbeitsprofile und unter macOS den Ring Look anpassen |
| Recent Conversions | Die letzten 10 Ergebnisse; klick eins an, um es zu zeigen. *Clear History* leert die Liste |
| Undo Last Conversion | Verschiebt die letzten Ergebnisse in den **Papierkorb**, sie lassen sich also noch wiederherstellen |
| Resize, Quality | Standardwerte für jede Konvertierung (unten) |
| Check for Updates… | Sucht jetzt nach einer neuen Version |
| Quit flipfile | Beendet die App |

Unter macOS passt sich das Symbol an helle und dunkle Menüleisten an; unter Windows zeigt/versteckt ein Linksklick und ein Rechtsklick öffnet das Menü; unter Linux ist das Menü der einzige Zugang.

**Standardgröße und -qualität für jede Konvertierung** (Tray-Menü):

| Resize | Quality *(JPG, AVIF, PDF)* |
|---|---|
| Original Size *(Standard)* | Best (95%) |
| 50% | High (90%) *(Standard)* |
| Max 3840 px (4K) | Balanced (80%) |
| Max 1920 px (Full HD) | Smaller File (65%) |
| Max 1280 px (HD) | |
| Max 800 px | |

Wenn du sie änderst, zeigt der Kreis ein kleines Abzeichen wie `1080p · 80%`. Bilder werden nie vergrößert. Die **Größenvorgaben** im ⌥ / Alt-Ring skalieren ein Foto in seinem eigenen Format, wenn du es direkt darauf ablegst; oder zeig auf eine, lass die Taste los und leg es dann auf ein Format, um zu skalieren *und* zu konvertieren.

</details>

<br>

<a id="supported-formats"></a>

## Unterstützte Formate

Über **150 Formate, Werkzeuge und Konvertierungen**, alle auf deinem Rechner verarbeitet.

<details open>
<summary><b>📸 Fotos und Bilder</b></summary>

| Format | Endungen | Lesen | Schreiben | Hinweise |
|---|---|:---:|:---:|---|
| **JPEG / JPG** | `.jpg`, `.jpeg` | ✓ | ✓ | Volle Farbauflösung bei High/Best; MS-SSIM-Abstimmung für größenorientierte Qualitäten |
| **PNG** | `.png` | ✓ | ✓ | Verlustfrei; Mehrkern-`oxipng`-Optimierung bei Compress und Lossless |
| **WebP** | `.webp` | ✓ | ✓ | Verlustbehaftet (folgt Quality) mit Screenshot-Abstimmung, oder verlustfrei |
| **HEIC / HEIF** | `.heic`, `.heif` | ✓ | ✓ *(macOS)* | Display P3 / sRGB; Hardware-Kodierung unter macOS |
| **AVIF** | `.avif` | ✓ | ✓ | AV1-Kompression; macOS-Encoder, sonst rav1e |
| **TIFF** | `.tiff`, `.tif` | ✓ | ✓ | Verlustfreies Deflate bei Compress |
| **BMP** | `.bmp` | ✓ | ✓ | 24 Bit ohne Alphakanal |
| **GIF** | `.gif` | ✓ | ✓ | Einzelbild; mehrere Fotos → animiertes GIF |
| **Windows ICO** | `.ico` | ✓ | ✓ | 16–256 px in einem Symbol |
| **Apple ICNS** | `.icns` | — | ✓ | Retina-Größen von 16–1024 px |
| **SVG** | `.svg` | — | ✓ | SVG, das verlustfreie PNG-Daten einbettet |
| **TGA** | `.tga` | ✓ | ✓ | Spiel- und VFX-Texturen, 24/32 Bit |
| **OpenEXR** | `.exr` | ✓ | ✓ | 32-Bit-Gleitkomma-HDR |
| **Radiance HDR** | `.hdr` | ✓ | ✓ | RGBE-HDR |
| **QOI** | `.qoi` | ✓ | ✓ | Schnell und verlustfrei |
| **JPEG XL** | `.jxl` | ✓ | ✓ | Verlustbehaftet und verlustfrei lesbar auf jedem System; verlustfrei geschrieben |
| **Netpbm PPM** | `.ppm` | ✓ | ✓ | Portable Pixmap |
| **Photoshop PSD** | `.psd` | ✓ *(System-Codec)* | — | Reduziertes Bild |
| **JPEG 2000** | `.jp2`, `.j2k` | ✓ *(System-Codec)* | — | |
| **Camera RAW** | `.dng`, `.cr2`, `.cr3`, `.nef`, `.arw`, `.orf`, `.rw2`, `.raf` | ✓ *(System-Codec)* | — | Canon, Nikon, Sony, Apple, Fuji, Olympus, Panasonic |

</details>

<details>
<summary><b>✨ Fotowerkzeuge</b></summary>

| Werkzeug | Segment | Was es tut |
|---|---|---|
| **Komprimierungsstufen** | ⌥ / Alt-Ring | Light · Balanced · Strong · Extreme, mit der Größe vor dem Ablegen |
| **Auf Zielgröße komprimieren** | `1 MB` · `500 KB` · `200 KB` · `100 KB` | Bleibt garantiert darunter, senkt dazu erst die Qualität und dann die Auflösung |
| **Lossless / Auto** | `Lossless` · `Auto` | `oxipng` / verlustfreies WebP / Deflate, ohne ein Pixel zu ändern, oder automatisch eine kleinere Datei |
| **AI Upscale** | `Upscale ›` `Photo` · `Text` · `Plain` (2× / 4×) | Photo: Textur und Gesichter, die eigenen Farben etwas frischer; Text: Schrift gelesen und scharf neu gesetzt; Plain: nur größer. Gleiches Format, bis 200 MP |
| **AI Colorize** | `Colorize` | Ein Schwarzweiß- oder Sepiafoto eingefärbt (DDColor), gleiche Größe und gleiches Format |
| **Hintergrund entfernen** | `Remove BG` *(macOS 14+)* | Motiv auf transparentem PNG per macOS Vision |
| **Transformieren** | `Rotate` · `Flip` · `B&W` | Um 90°/180° drehen, spiegeln, Graustufen, im eigenen Dateiformat |
| **Square 1:1** | `Square 1:1` | Füllt zu einem Quadrat auf, ohne zuzuschneiden (Weiß hinter JPG/BMP, sonst transparent) |
| **Animiertes GIF** | `GIF anim` | Mehrere Fotos → ein GIF in Endlosschleife |
| **Slides** | `Slides` | Ein Foto → eine 16:9-Folie; mehrere → eine Präsentation |
| **Metadaten entfernen** | `Clean EXIF` | Entfernt EXIF, GPS, XMP, IPTC und Kommentare; verlustfrei bei JPG und PNG, Farbprofile bleiben |

</details>

<details>
<summary><b>📄 Dokumente und Office</b></summary>

| Format | Endungen | Lesen | Schreiben | Hinweise |
|---|---|:---:|:---:|---|
| **PDF** | `.pdf` | ✓ | ✓ | Eingebautes Typst und PDFium; → bearbeitbares Word, Folien oder Bilder (200 dpi); mehrere PDFs und Fotos → ein zusammengeführtes PDF |
| **Word** | `.docx` | ✓ | ✓ | Layout, Tabellen, Formatvorlagen, Bilder; → PDF, PPTX, MD, TXT, HTML, RTF, EPUB, ODT |
| **WORD OCR** | Scans und Fotos → `.docx` | ✓ | ✓ | macOS Vision / Windows-OCR, Scan als Hintergrund erhalten |
| **Altes Word** | `.doc`, `.dot` | ✓ | — | Über Word oder LibreOffice, wenn installiert |
| **PowerPoint** | `.pptx`, `.ppsx`, `.pptm`, `.potx` | ✓ | ✓ | → PDF, Bilder, Word-Handout, Gliederungen; alles → Folien |
| **Altes PowerPoint** | `.ppt`, `.pps`, `.pot`, `.odp` | ✓ | — | Über PowerPoint oder LibreOffice (`.odp`-Gliederungen eingebaut) |
| **Markdown / TXT / HTML / RTF / EPUB / ODT** | `.md`, `.txt`, `.html`, `.rtf`, `.epub`, `.odt` | ✓ | ✓ | In jede Richtung, und → Word, PDF, Folien |
| **AI Summary** *(macOS)* | jedes Dokument, jeder Scan, jede Aufnahme | ✓ | `.md` | Apple Intelligence auf diesem Mac |

</details>

<details>
<summary><b>📊 Tabellen und Daten</b></summary>

| Format | Endungen | Lesen | Schreiben | Hinweise |
|---|---|:---:|:---:|---|
| **Excel** | `.xlsx`, `.xlsm` | ✓ | ✓ | Druckt jedes Blatt mit Excels Zahlenformaten als PDF |
| **Altes Excel und Calc** | `.xls`, `.xlt`, `.ods` | ✓ | — | Über Excel oder LibreOffice |
| **CSV / TSV** | `.csv`, `.tsv`, `.tab` | ✓ | ✓ | Trennzeichen erkannt; führende Nullen bleiben |
| **JSON / YAML / XML** | `.json`, `.yaml`, `.yml`, `.xml` | ✓ | ✓ | Datensätze ⇄ Tabellen |
| **SQL** | `.sql` | — | ✓ | `CREATE TABLE` + `INSERT INTO` aus jeder Tabelle |
| **Markdown-Tabellen** | `.md` | ✓ | ✓ | GitHub-Variante |

</details>

<details>
<summary><b>🎬 Video, 🎵 Audio und 🎙️ Sprache</b></summary>

| Format / Werkzeug | Lesen | Schreiben | Hinweise |
|---|:---:|:---:|---|
| **MP4** (H.264 + AAC), **MOV**, **WEBM** (VP9 + Opus), **MKV**, **AVI**, **FLV** | ✓ | ✓ | |
| **GIF-Clip** | ✓ | ✓ | 12 fps, mit Lanczos skaliert |
| **Compress** (Stufen oder Video → Tools), **Mute**, **Ton extrahieren**, **1080p**, **720p** | ✓ | ✓ | Mute und Compress unter macOS und Windows eingebaut |
| **MP3**, **WAV**, **M4A (AAC)**, **FLAC**, **OGG**, **AIFF**, **OPUS**, **AAC**, **CAF**, **ALAC**, **WMA** | ✓ | ✓ | Leg ein Video ab, um seine Tonspur zu extrahieren |
| **Untertitel / Transkripte** | Aufnahmen und Videos | SRT · VTT · ASS · LRC · SBV · TXT · DOCX · MD | Whisper `small`, 99 Sprachen |
| **Untertiteldateien** | SRT · VTT · ASS/SSA · LRC · SBV | SRT · VTT · ASS · LRC · SBV · TXT · DOCX · MD | Umgewandelt, nicht transkribiert |

*`ffmpeg` wird verwendet, wenn installiert (alle Formate und Werkzeuge). Ohne es: macOS kann WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF, MP4, MOV, Mute, 1080p, 720p und Compress; Windows kann MP4, Mute, 1080p, 720p und Compress; Linux braucht `ffmpeg` für Video und Audio. Untertitel und Transkripte lesen den Ton auf jedem System selbst.*

</details>

<details>
<summary><b>🗂️ Archive</b></summary>

| Format | Endungen | Lesen | Schreiben | Hinweise |
|---|---|:---:|:---:|---|
| **ZIP** | `.zip`, `.zipx` | ✓ | ✓ | Deflate auf allen Kernen; liest Deflate64, BZip2, LZMA, XZ, Zstandard, PPMd |
| **7-Zip** | `.7z` | ✓ | ✓ | LZMA2, solid, auf allen Kernen; liest LZMA, BZip2, Deflate, PPMd, Zstandard |
| **TAR** | `.tar` | ✓ | ✓ | GNU und POSIX, lange Namen, Links |
| **TAR.GZ / .XZ / .ZST / .BZ2 / .LZ** | `.tar.gz`, `.tgz`, `.tar.xz`, `.txz`, `.tar.zst`, `.tar.bz2`, `.tar.lz` | ✓ | ✓ *(nicht LZ)* | XZ und Zstandard auf allen Kernen |
| **Einzelne komprimierte Dateien** | `.gz`, `.xz`, `.zst`, `.bz2`, `.lz` | ✓ | — | `server.log.gz` → `server.log` |
| **RAR, ISO, CAB, XAR, CPIO, DEB, .Z** | `.rar`, `.iso`, `.cab`, … | ✓ | — | Über das eigene Archivprogramm des Systems (bsdtar); RAR unter macOS und Windows 11 |
| **Schriften** | `.ttf`, `.otf`, `.woff`, `.woff2` | ✓ | ✓ | WOFF2 mit glyf-Transformation; Tabellen bleiben, wie sie sind |

</details>

<details>
<summary><b>Wo Ergebnisse gespeichert werden</b></summary>

flipfile **überschreibt nie** eine Datei. Ist ein Name vergeben, wird `_2`, `_3`, … angehängt.

| Aktion | Ergebnis |
|---|---|
| `photo.png` in JPG umwandeln | `photo_converted.jpg` (neben dem Original) |
| Mehrere Bilder oder PDFs → PDF / mehrere Bilder → PowerPoint | `firstfile_merged.pdf` / `firstimage_merged.pptx` |
| Word / Excel / PowerPoint → PDF | `report_converted.pdf` |
| PDF → Word | `report_converted.docx` |
| Mehrseitiges PDF oder Word → PNG | Ordner `document_pages/` mit `page-01.png`, … |
| Komprimierungsstufen, Zielgröße, verlustfrei | `photo_compressed.jpg` · `photo_200kb.jpg` · `photo_lossless.png` |
| AI upscale | `photo_2x.jpg` / `photo_4x.jpg` |
| Hintergrund entfernen / Metadaten entfernen | `photo_nobg.png` / `photo_clean.jpg` |
| Drehen / spiegeln / Graustufen / quadratisch | `photo_rotated.jpg` · `photo_flipped.jpg` · `photo_grayscale.jpg` · `photo_square.jpg` |
| Mehrere Bilder → animiertes GIF | `firstimage_animated.gif` |
| Video → GIF / Mute / 1080p | `clip_animated.gif` · `clip_muted.mp4` · `clip_1080p.mp4` |
| Transcribe → SRT / VTT / TXT / Word / MD | `clip.srt` · `clip.vtt` · `clip_transcript.txt` · `clip_transcript.docx` · `clip_transcript.md` |
| AI Summary | `report_summary.md` |
| Files → ZIP / 7Z / TAR.GZ | `Photos.zip` (ein Ordner) · `report.zip` (eine Datei) · `Archive.zip` (mehrere) |
| Extract | die Datei oder der Ordner im Archiv, oder ein Ordner mit dem Namen des Archivs |
| PDF → Split / Rotate / Images / Unlock | Ordner `report_pages/` · `report_rotated.pdf` · Ordner `report_images/` · `report_unlocked.pdf` |
| Schrift → WOFF2 / WOFF / TTF | `Brand.woff2` · `Brand.woff` · `Brand.ttf` (gleicher Name, daneben) |
| Untertiteldatei → anderes Format | `film.vtt` · `film.ass` · `film.lrc` · `film_transcript.txt` |
| Eingefügtes Bild aus der Zwischenablage | `~/Downloads/Clipboard 2026-10-20 at 14.03.12.png` |

</details>

<details>
<summary><b>Hinweise je Plattform</b></summary>

| | macOS | Windows | Linux |
|---|---|---|---|
| HEIC / AVIF lesen | Eingebaut (ImageIO) | Kostenlose **HEIF Image Extensions** (und **AV1 Video Extension** für AVIF) aus dem Microsoft Store; flipfile sagt dir, wenn sie fehlen | Noch nicht unterstützt |
| HEIC schreiben | ✓ | — | — |
| ⌥ / Alt-Komprimierungsring | ✓ | ✓ | Vorgaben im Tray-Menü |
| Video ohne `ffmpeg` | MP4, MOV, Mute, 1080p, 720p, Compress | MP4, Mute, 1080p, 720p, Compress | Braucht `ffmpeg` |
| Audio ohne `ffmpeg` | WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF | Nur Komprimierungsstufen | Braucht `ffmpeg` |
| Remove BG | macOS 14+ | — | — |
| WORD OCR | Vision | Windows.Media.Ocr | — |
| AI Summary | macOS 26 + Apple Intelligence | — | — |
| AI Upscale | Neural Engine + GPU | DirectX-12-GPU (DirectML) | CPU |
| Neusatz bei Upscale Text | Vision OCR | Windows.Media.Ocr | — (originalgetreu vergrößert) |
| Transcribe | GPU bei Apple Silicon | CPU | CPU (AVX2) |
| Glaseffekt | Natives Liquid Glass (macOS 26+), davor Unschärfe | Fast deckend (CSS) | Fast deckend (CSS) |

</details>

<br>

<a id="privacy--security"></a>

## Datenschutz und Sicherheit

flipfile arbeitet **offline**: Dateien verlassen nie deinen Computer, es gibt kein Konto und keine Telemetrie. Die einzige automatische Netzwerkanfrage ist die Update-Prüfung, die `latest.json` aus den GitHub Releases dieses Repositorys liest und nichts über dich oder deine Dateien sendet; ein Update wird nur installiert, wenn es die Signatur des Maintainers trägt. Dazu kommt nur das Übersetzungsmodell für Translate, das von Hugging Face geladen wird, wenn du es im Ring Workshop anforderst. KI-Zusammenfassungen schreibt das **geräteinterne** Modell von Apple Intelligence, und Transkription und Hochskalierung laufen mit mitgelieferten Modellen, auch dort wird also nichts hochgeladen.

<details>
<summary><b>Gespeicherte Daten im Detail</b></summary>

Zwei kleine Dateien im App-Datenordner:

| Datei | Inhalt |
|---|---|
| `history.json` | Pfade deiner letzten 50 Konvertierungen (für *Recent Conversions* und *Undo*) |
| `settings.json` | Deine Resize- und Quality-Auswahl, Keep on Top und Show in Dock |

| System | App-Datenordner |
|---|---|
| macOS | `~/Library/Application Support/com.satria.flipfile/` |
| Windows | `%APPDATA%\com.satria.flipfile\` |
| Linux | `~/.local/share/com.satria.flipfile/` |

Dein Ring-Workshop-Layout, deine Arbeitsprofile und dein Ring Look liegen im eigenen Speicher des App-Fensters (`localStorage`) auf deinem Computer. Eingefügte Bilder aus der Zwischenablage werden zuerst in den Cache-Ordner der App geschrieben; diese Kopie wird beim nächsten Einfügen ersetzt und bei jedem Start gelöscht. *Clear History* im Tray-Menü leert `history.json`. Dateien, die über das Fenster gezogen werden, können gelesen werden, um komprimierte Größen zu schätzen, werden aber nie konvertiert, und daneben wird nichts geschrieben, bevor du sie ablegst.

</details>

<details>
<summary><b>Sicherheit, Schicht für Schicht</b></summary>

flipfile öffnet Dateien aus beliebigen Quellen und ist deshalb so gebaut, dass es sicher bleibt, auch wenn in einer Schicht etwas schiefgeht.

| Schicht | Schutz |
|---|---|
| **Content Security Policy** (`tauri.conf.json`) | Die Oberfläche darf nur die eigenen Skript-, Stil- und Schriftdateien der App ausführen. Kein `eval`, keine Inline-Skripte oder Event-Handler, keine entfernten Bilder, Frames oder Netzwerkanfragen. `default-src 'none'`. |
| **CSP des Dev-Servers** (`vite.config.ts`) | `tauri dev` bekommt dieselbe Richtlinie vom Vite-Dev-Server (ohne Inline-Skripte/-Stile, die Hot Reload braucht). |
| **Eingefrorene Prototypen** | `freezePrototype` blockiert Prototype-Pollution-Angriffe im Webview. |
| **Minimale Berechtigungen** (`capabilities/`) | Die Oberfläche kann nur Ereignissen zuhören, den Skalierungsfaktor lesen, das Fenster bewegen, eine Datei anzeigen und flipfiles eigene Befehle aufrufen. Das Zusammenfassungspanel und die Benachrichtigungsblase können nur ihre eigene Aufgabe erledigen. Alles andere wird abgelehnt. |
| **App-Befehle unter der ACL** (`build.rs`) | flipfiles eigene Befehle sind in einem `AppManifest` deklariert, sodass Berechtigungen für sie genauso gelten wie für Plugin-Befehle. |
| **Nur vom Nutzer freigegebene Dateien** (`src-tauri/src/state/grants.rs`) | Das Backend konvertiert nur Dateien, die der Nutzer tatsächlich abgelegt oder eingefügt hat, erfasst aus dem nativen Ereignis, bevor die Oberfläche sie sieht. Der Ausgabeordner wird in Rust festgelegt, nie von der Oberfläche. |
| **Eingabeprüfungen** | Namen eingefügter Bilder werden bereinigt; Werte der Fenstergeometrie werden auf ihren Bereich geprüft. |
| **Speichersichere Dekodierung** | Bilder werden in Rust dekodiert; HEIC/AVIF vom Betriebssystem; PDFs von PDFium, festgelegt auf eine bekannte Version. |
| **Festgelegte Downloads** (`scripts/fetch-*.mjs`) | PDFium, die KI-Modelle und ONNX Runtime sind per SHA-256 festgelegt und werden bei jedem Build erneut geprüft; jede Abweichung stoppt den Build. |
| **Office-Apps laufen sicher** (`src-tauri/src/office/apps.rs`) | Dateipfade werden als Argumente übergeben, nie in Skripttext eingefügt; jeder Lauf hat ein Zeitlimit; LibreOffice bekommt ein privates, temporäres Profil. Word-Dokumente werden mit Größenlimits gelesen (keine Zip-Bomben), externe Links werden nie verfolgt, und Text wird vor dem Satz maskiert. |
| **KI im eigenen Prozess** (`src-tauri/intelligence/main.swift`) | Apple Intelligence läuft in einem kleinen Hilfsprogramm, `flipfile-ai`, das nur den Text des Dokuments bekommt und sonst nichts. Ein Modell, das hängt oder abstürzt, kann die App nicht mitreißen. |
| **Offline** | Keine Telemetrie und keine entfernten Inhalte; der Webview kann nur mit der App selbst sprechen. |

Lade flipfile **nur aus den GitHub Releases dieses Repositorys** herunter (oder über den Homebrew-Tap und Winget, die darauf verweisen). Um eine Sicherheitslücke zu melden, eröffne bitte kein öffentliches Issue; siehe [SECURITY.md](SECURITY.md).

</details>

<br>

<a id="faq"></a>

## FAQ

<details>
<summary><b>Ist flipfile wirklich kostenlos?</b></summary>

Ja. Es ist Open Source unter der MIT-Lizenz: keine Testversion, keine Pro-Stufe, kein Wasserzeichen, kein Konto.

</details>

<details>
<summary><b>Lädt es meine Dateien irgendwo hoch?</b></summary>

Nein. Jede Konvertierung, Komprimierung, Hochskalierung, Transkription und Zusammenfassung läuft auf deinem Computer. Schalte das WLAN aus, und alles funktioniert weiter. Die einzige automatische Anfrage ist die Update-Prüfung bei GitHub Releases. Nur wenn du im Ring Workshop ein Übersetzungsmodell anforderst, wird es von Hugging Face geladen.

</details>

<details>
<summary><b>Warum ist der Download etwa 600 MB groß?</b></summary>

Er bringt seine eigenen KI-Modelle mit, damit später nichts heruntergeladen oder an einen Server geschickt werden muss: etwa 190 MB für Whisper (Transkription), etwa 140 MB für Hochskalierung und Gesichtswiederherstellung und etwa 300 MB für Upscale Photo, Upscale Text (mit den freien Schriften, in denen es setzt) und Colorize, dazu PDFium und die Typst-Satz-Engine für Office-Dokumente. Unter Windows und Linux ist außerdem ONNX Runtime enthalten.

</details>

<details>
<summary><b>Brauche ich Microsoft Office, LibreOffice oder ffmpeg?</b></summary>

Nicht für Dokumente: flipfile hat eigene Engines für Word, Excel und PowerPoint (alte `.doc`-/`.xls`-/`.ppt`-Dateien brauchen Office oder LibreOffice). Bei Video und Audio hängt es vom System ab: macOS erledigt die gängigen Formate selbst, Windows erledigt MP4, Mute, 1080p, 720p und Compress, und Linux braucht `ffmpeg` (`sudo apt install ffmpeg`). Mit installiertem `ffmpeg` stehen überall alle Formate und Werkzeuge bereit. Transcribe braucht es für die gängigen Formate nie.

</details>

<details>
<summary><b>Warum warnt mein Mac oder PC beim ersten Mal?</b></summary>

flipfile ist noch nicht mit einer kostenpflichtigen Apple Developer ID oder einem Windows-Codesignaturzertifikat signiert, daher erkennen Gatekeeper und SmartScreen den Herausgeber nicht. Es wurde nichts beanstandet; siehe [Erster Start](#download) für den einmaligen Klick und [Prüfe deinen Download](#download), um die Datei selbst zu prüfen.

</details>

<details>
<summary><b>Welche Funktionen brauchen einen Mac?</b></summary>

AI Summary braucht einen Mac mit Apple Intelligence (macOS 26, Apple Silicon); Remove BG braucht macOS 14+; HEIC schreiben gibt es nur unter macOS. WORD OCR funktioniert unter macOS und Windows. Alles andere, einschließlich Transcribe, AI Upscale und der Komprimierungsstufen, funktioniert auch unter Windows. Unter Linux funktionieren Dokumente, Fotos, Transcribe und AI Upscale sofort; Video und Audio brauchen `ffmpeg`, und den ⌥ / Alt-Ring gibt es noch nicht (nutze Resize / Quality im Tray-Menü).

</details>

<details>
<summary><b>Wie aktualisiere ich?</b></summary>

flipfile sucht ein paar Sekunden nach dem Start nach Updates; gibt es eins, klick im Dialog auf **Update Now**. Du kannst auch **Check for Updates…** im Tray-Menü wählen oder `brew upgrade --cask flipfile` / `winget upgrade wcksnrdn.flipfile` ausführen. Eine aus dem Microsoft Store installierte Kopie hält der Store aktuell.

</details>

<details>
<summary><b>Etwas wurde nicht konvertiert. Was nun?</b></summary>

Die Sprechblase neben dem Kreis sagt Datei für Datei, was fehlgeschlagen ist und warum. Gängige Lösungen stehen unter [Troubleshooting](README.md#for-developers) (englisch); ansonsten [eröffne bitte ein Issue](https://github.com/wcksnrdn/flipfile/issues) mit dem Dateityp und deinem Betriebssystem.

</details>

<br>

## Für Entwickler

Wie du flipfile ausführst, baust und testest, die Projektstruktur, die Funktionsweise, Details zur Office-Engine und die Fehlerbehebung findest du in der [englischen README](README.md#for-developers). Fehlerberichte, Ideen und Pull Requests sind willkommen; lies bitte zuerst [CONTRIBUTING.md](CONTRIBUTING.md).

<br>

## Danksagung

flipfile steht auf großartiger Open-Source-Arbeit: [Tauri](https://tauri.app), [Typst](https://typst.app), [PDFium](https://pdfium.googlesource.com/pdfium/) (über [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries)), [whisper.cpp](https://github.com/ggml-org/whisper.cpp) und OpenAIs [Whisper](https://github.com/openai/whisper), [Silero VAD](https://github.com/snakers4/silero-vad), [Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN), [RestoreFormer++](https://github.com/wzhouxiff/RestoreFormerPlusPlus), [4xFaceUpSharpLDAT](https://github.com/Phhofm/models), [YuNet](https://github.com/opencv/opencv_zoo), [ONNX Runtime](https://onnxruntime.ai), [Symphonia](https://github.com/pdeljanov/Symphonia), [lopdf](https://github.com/J-F-Liu/lopdf), [oxipng](https://github.com/shssoichiro/oxipng), [rav1e](https://github.com/xiph/rav1e), [4xNomos8kSC](https://github.com/Phhofm/models/releases/tag/4xNomos8kSC), [FBCNN](https://github.com/jiaxi-jiang/FBCNN), [DDColor](https://github.com/piddnad/DDColor), [zip](https://github.com/zip-rs/zip2), [sevenz-rust2](https://github.com/hasenbanck/sevenz-rust2), [jxl-oxide](https://github.com/tirr-c/jxl-oxide) und [ttf-parser](https://github.com/harfbuzz/ttf-parser). Die Lizenzen der Modelle stehen in [`src-tauri/models/LICENSES.md`](src-tauri/models/LICENSES.md).

<br>

<div align="center">

<img src="src-tauri/icons/128x128.png" width="64" alt="">

**flipfile** &nbsp;·&nbsp; Drop. Flip. Done.

[**Kostenlos herunterladen**](https://github.com/wcksnrdn/flipfile/releases/latest) &nbsp;·&nbsp; [flipfile.satria.cloud](https://flipfile.satria.cloud)

<sub>[MIT](LICENSE) © wcksnrdn</sub>

<sub>Diese Software basiert teilweise auf der Arbeit der Independent JPEG Group.</sub>

</div>
