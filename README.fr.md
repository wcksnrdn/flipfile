<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="120" alt="Icône de flipfile">

# flipfile

### Dépose. Vise. C'est fait.

**Un cercle de verre sur ton bureau, et c'est tout ton convertisseur de fichiers.**<br>
Convertis, compresse, agrandis et transcris photos, PDF, Word, Excel, PowerPoint, données, vidéos, audio, scans et enregistrements,<br>
**entièrement sur ton ordinateur**.<br>
Pas d'envoi. Pas de compte. Pas d'attente.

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

<img src="docs/media/hero.webp" width="100%" alt="Introduction de flipfile : une carte avec une photo HEIC tombe sur le cercle de verre et se retourne en JPG, puis continue de se retourner de plus en plus vite, chaque retournement laissant une carte, jusqu'à ce que les cartes de tous les formats et outils forment un mur et que le compteur dépasse 150 ; une vague retourne le mur et le dos des cartes forme le logo et le nom de flipfile, avec No uploads, No account, Free & open source ; puis les cartes se replient dans la première">

<br>

[English](README.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **Français** · [Português (Brasil)](README.pt-BR.md) · [Bahasa Indonesia](README.id.md) · [Bahasa Melayu](README.ms.md)

[**Télécharger**](#download) &nbsp;·&nbsp; [Nouveautés](#whats-new) &nbsp;·&nbsp; [Fonctionnalités](#features) &nbsp;·&nbsp; [Utilisation](#how-to-use) &nbsp;·&nbsp; [Formats](#supported-formats) &nbsp;·&nbsp; [Confidentialité](#privacy--security) &nbsp;·&nbsp; [FAQ](#faq) &nbsp;·&nbsp; [Site web](https://flipfile.satria.cloud)

</div>

> [!NOTE]
> Ceci est une traduction du [README en anglais](README.md) et peut avoir un peu de retard sur lui. Les noms des boutons, des menus et des tranches de l'anneau restent en anglais, comme dans l'application.

<br>

<a id="whats-new"></a>

## Nouveautés de la 0.16

> [!TIP]
> **Des PDF où l'on peut chercher.** Dépose un PDF scanné ou une photo de document sur **Searchable** (Office → PDF Tools, macOS et Windows) : il garde exactement son apparence, mais tu peux maintenant y chercher, sélectionner et copier le texte.

- **Plus d'outils PDF** : **Numbers** pour numéroter toutes les pages, **Watermark** avec le texte de ton choix, et **Pages** pour réorganiser, faire pivoter et supprimer des pages dans une carte à côté du cercle. Les PDF fusionnés gardent leurs formulaires à remplir et leurs signets. [Plus ↓](#office-word-excel-powerpoint)
- **Liquid glass** *(macOS)* : le cercle devient du verre transparent, et l'Atelier des anneaux a du vrai verre derrière lui.
- **Ring Look** *(macOS)* : des thèmes de couleur pour l'Atelier des anneaux (Midnight, Ocean, Violet, Rose, Sunset, Forest, ou ta propre couleur), plus des curseurs pour le givre des tranches et l'assombrissement de l'Atelier.
- **Show in Dock** *(macOS)* : décoche-le dans le menu de la barre des menus pour que flipfile ne vive que dans la barre des menus. Demandé par [@beckermattan](https://github.com/beckermattan).

Tous les détails sont dans le [CHANGELOG](CHANGELOG.md) (en anglais).

<br>

## Pourquoi flipfile

<table>
<tr>
<td width="33%" valign="top">

### 🔒 Privé avant tout
Chaque conversion se fait sur ton ordinateur. Tes fichiers ne le quittent jamais : pas de compte, pas de télémétrie. Coupe le Wi-Fi, ça marche quand même.

</td>
<td width="33%" valign="top">

### ⚡ Fait en un instant
Pas d'envoi, pas de file d'attente, pas de « ton téléchargement commence dans 30 secondes ». Glisse sur le cercle, vise un format, lâche. Le résultat apparaît à côté de l'original.

</td>
<td width="33%" valign="top">

### 🧰 Il fait tout
Plus de 150 formats et outils : HEIC d'iPhone, PDF ⇄ Word, Excel et PowerPoint → PDF, formats de données, vidéo, audio, OCR, compression, agrandissement, suppression d'arrière-plan, sous-titres et transcriptions.

</td>
</tr>
<tr>
<td width="33%" valign="top">

### ✦ L'IA, sur ta machine
**Transcribe** (Whisper), **AI Upscale** (basé sur Real-ESRGAN, avec restauration des visages) et **AI Summary** (Apple Intelligence) tournent tous en local. Pas de crédits, pas de cloud, pas de filigrane.

</td>
<td width="33%" valign="top">

### 🖨️ Fidèle à Office
Word, Excel et PowerPoint deviennent des PDF qui ressemblent aux originaux, **sans rien installer**. flipfile a son propre moteur de mise en page et utilise Office ou LibreOffice si tu les as.

</td>
<td width="33%" valign="top">

### 💸 Gratuit et open source
Licence MIT, compilé publiquement sur GitHub Actions, avec des sommes de contrôle et une provenance de build signée pour chaque installateur. Pour Mac, Windows et Linux.

</td>
</tr>
</table>

<details>
<summary><b>flipfile face aux convertisseurs en ligne</b></summary>

| | **flipfile** | Convertisseur en ligne typique |
|---|---|---|
| Où vont tes fichiers | Nulle part : ils sont convertis sur ton ordinateur | Envoyés sur le serveur de quelqu'un d'autre |
| Compte obligatoire | Non | Souvent, pour les gros fichiers |
| Limites de temps, de taille ou par jour en gratuit | Aucune | Courantes |
| File d'attente | Aucune | Courante en gratuit |
| Filigranes et publicités | Aucun | Courants |
| Fonctionne hors ligne | Oui | Non |
| Prix | Gratuit (MIT) | Abonnement au-delà du gratuit |

</details>

<br>

## En action

<table>
<tr>
<td width="50%" valign="top">

**Glisse, vise, lâche**<br>
<sub>Les tranches s'allument quand tu te diriges vers elles. Lâche, c'est fait. Le résultat atterrit à côté de l'original.</sub>

<img src="docs/media/drag.webp" width="100%" alt="Une photo HEIC est glissée sur flipfile et lâchée sur JPG">

</td>
<td width="50%" valign="top">

**Vois la taille compressée avant**<br>
<sub>Maintiens ⌥ Option / Alt pendant le glisser : choisis un niveau et vois la nouvelle taille avant de lâcher.</sub>

<img src="docs/media/compress.webp" width="100%" alt="Option affiche l'anneau de compression, une photo rétrécit de 85 %">

</td>
</tr>
<tr>
<td width="50%" valign="top">

**Par lots, d'un coup**<br>
<sub>Sélectionne dix photos, dépose-les ensemble ; elles sortent une à une.</sub>

<img src="docs/media/batch.webp" width="100%" alt="Dix photos converties en WEBP d'un coup, chacune avec une coche">

</td>
<td width="50%" valign="top">

**PDF → Word modifiable**<br>
<sub>Tableaux, colonnes, en-têtes et images reconstruits, pas collés comme une image.</sub>

<img src="docs/media/pdf.webp" width="100%" alt="Un PDF converti et ouvert dans Word, tableau et deux colonnes mis en évidence">

</td>
</tr>
<tr>
<td width="50%" valign="top">

**Scans et photos → texte**<br>
<sub>WORD OCR lit les tickets et les pages scannées avec la reconnaissance de texte de ton ordinateur.</sub>

<img src="docs/media/ocr.webp" width="100%" alt="Une photo de ticket devient un document Word modifiable">

</td>
<td width="50%" valign="top">

**Fonctionne hors ligne**<br>
<sub>Coupe le Wi-Fi et convertis quand même. Rien n'est envoyé.</sub>

<img src="docs/media/offline.webp" width="100%" alt="Le Wi-Fi est coupé depuis la barre des menus">

</td>
</tr>
</table>

<br>

<a id="features"></a>

## Fonctionnalités

| | Fonction | Ce qu'elle fait | Systèmes |
|---|---|---|---|
| 🗜️ | [**Niveaux de compression**](#compress-levels) | 4 niveaux pour photos, PDF, Word/Excel/PowerPoint, OpenDocument, EPUB, GIF, vidéos et enregistrements, avec la taille avant de lâcher | macOS · Windows *(Linux : préréglages dans le menu)* |
| 🎙️ | [**Transcribe**](#transcribe) | Enregistrements et vidéos → sous-titres SRT/VTT/ASS, paroles synchronisées LRC, ou transcription TXT, Word ou Markdown, en 99 langues ; convertit aussi les fichiers de sous-titres entre formats | macOS · Windows · Linux |
| 🗂️ | [**Archives**](#archives) | Fichiers et dossiers → ZIP, 7Z, TAR.GZ, TAR.XZ, TAR.ZST, TAR.BZ2 ; extrait ZIP, 7Z, RAR, TAR, GZ, ISO et plus ; convertit d'un format d'archive à l'autre | macOS · Windows · Linux |
| 🔤 | [**Polices**](#fonts) | TTF/OTF ⇄ WOFF ⇄ WOFF2, toutes les tables conservées | macOS · Windows · Linux |
| 🔍 | [**AI Upscale**](#ai-upscale) | Photos 2× et 4× avec de vraies textures et des visages HD, couleurs intactes ; documents et captures d'écran avec un texte retapé net ; colorisation du noir et blanc | macOS · Windows · Linux |
| ✦ | [**AI Summary**](#ai-summary) | Explique n'importe quel document ou enregistrement : titre, points clés, chiffres, tâches, avec questions-réponses | macOS 26 avec Apple Intelligence |
| 📄 | [**Office**](#office-word-excel-powerpoint) | Word ⇄ PDF, Excel → PDF, PowerPoint ⇄ PDF/Word/images, n'importe quoi → diapositives | macOS · Windows · Linux |
| 🔤 | [**WORD OCR**](#office-word-excel-powerpoint) | Documents scannés et photos → Word modifiable | macOS · Windows |
| 🎨 | [**Photo Editor**](#photo-editor) | Réglages, looks, recadrage, rotation, miroir et redimensionnement à côté du cercle, enregistrement en pleine résolution | macOS · Windows · Linux |
| 🖼️ | [**Photos**](#photos) | 20 formats d'image dont HEIC, AVIF, JPEG XL, EXR et RAW, plus suppression d'arrière-plan, transformations, carré, GIF, ICO/ICNS | macOS · Windows · Linux |
| 🎬 | [**Vidéo et audio**](#video--audio) | MP4, MOV, WEBM, MKV, AVI, FLV, clips GIF, coupure du son, extraction audio, 1080p/720p, 11 formats audio | macOS · Windows · Linux *(certains avec `ffmpeg`)* |
| 🧩 | [**Ring Workshop**](#make-it-yours) | Réorganise les anneaux, crée les tiens, change de profil d'espace de travail | macOS · Windows · Linux |

<a id="compress-levels"></a>

### Niveaux de compression

Maintiens <kbd>⌥ Option</kbd> (macOS) ou <kbd>Alt</kbd> (Windows) pendant que tu glisses. L'anneau propose quatre niveaux de compression, **Light · Balanced · Strong · Extreme**, plus les préréglages de taille **50% · 1080p · 720p · Original**. Vise un niveau et le cercle te dit le résultat **avant que tu lâches**, par exemple `4.2 MB → 610 KB` ou `−85% · Fine detail softens · max 1920 px`, et chaque tranche de niveau affiche sa taille estimée. Tu peux aussi placer ces niveaux sur n'importe quel anneau dans le **Ring Workshop** (catégorie *Compress*) : ils y affichent les mêmes tailles, sans touche à maintenir.

| Niveau | Photo | PDF *(ses images ; le texte reste net et sélectionnable)* | Word, Excel, PowerPoint, OpenDocument *(leurs images, à leur taille affichée)* | EPUB | GIF animé | Vidéo (MP4) | Enregistrement (M4A) |
|---|---|---|---|---|---|---|---|
| **Light** | Identique à l'œil | images à 200 dpi | images à 200 dpi | images max. 2400 px | toutes les images, couleurs exactes | identique à l'œil, max. 1080p | 160 kbps |
| **Balanced** | Presque indiscernable | images à 150 dpi | images à 150 dpi | images max. 1800 px | moins de couleurs | un peu plus douce, max. 1080p | 128 kbps |
| **Strong** | Les détails fins s'adoucissent, max. 1920 px | images à 110 dpi | images à 110 dpi | images max. 1400 px | max. 480 px | plus douce, 720p | 96 kbps |
| **Extreme** | Visiblement plus doux, max. 1280 px | images à 72 dpi | images à 72 dpi | images max. 1000 px | une image sur deux, max. 320 px | blocs en mouvement, 480p | 48 kbps mono |

- **Les documents restent des documents** : un `.docx` revient en `.docx` avec son texte, ses styles, ses équations, ses graphiques, ses macros et sa mise en page intacts. Comme *Compresser les images* dans Word, chaque image est réduite à la résolution du niveau pour sa taille affichée dans le document, recadrage compris. Les photos collées en PNG deviennent JPEG à partir de Balanced (les captures d'écran et les images transparentes restent PNG), et les vidéos et enregistrements d'une présentation reçoivent le débit du niveau. Fonctionne avec DOCX, XLSX, PPTX (y compris avec macros et modèles), ODT, ODS, ODP, ODG et EPUB. Les documents signés ne sont pas touchés, car toute modification casserait leur signature. Les anciens `.doc`, `.xls` et `.ppt` doivent d'abord être enregistrés au format récent.
- **Les GIF restent animés** : chaque image ne garde que ce qui change, avec une palette partagée quand c'est plus petit.
- **Camera RAW, PSD et JPEG 2000** deviennent JPG à chaque niveau sur macOS et Windows (`CR2 → JPG`).
- **Mesuré, pas deviné** : les photos, PDF, documents et GIF sont vraiment compressés en mémoire pour obtenir leur taille. Vidéos et enregistrements (y compris ceux d'une présentation) sont calculés d'après leur durée (`≈`, à environ 5 % près pour une vidéo sur Mac).
- **Jamais plus gros** : un fichier qui ne peut pas rétrécir est copié et indique "Already compact". Les résultats arrivent à côté de l'original sous `name_compressed.ext`.
- **Le format d'origine quand il gagne** : JPG, WebP, AVIF et HEIC gardent leur format. PNG et TIFF restent sans perte en Light, puis deviennent JPG (ou WebP s'ils sont transparents) à partir de Balanced, et flipfile le signale (`PNG → JPG`).
- **Intégré sur macOS et Windows** : vidéos et enregistrements sont réencodés avec `ffmpeg` si tu l'as, sinon avec AVFoundation sur macOS (encodeur matériel : une vidéo 1080p de 47 secondes en 2 à 8 secondes) et Media Foundation sur Windows. Linux a besoin de `ffmpeg`. Les vidéos verticales restent verticales.
- **Une bulle qui résume** : après le dépôt, une bulle affiche la taille, l'économie, les **gains** (espace libéré, les limites d'envoi ou de pièce jointe où il rentre maintenant) et les **contreparties**, avec un bouton pour ouvrir le résultat.

> Sous Windows, maintenir Alt en glissant depuis l'Explorateur demande normalement de « créer un raccourci », mais flipfile se contente de lire le fichier glissé : il ne déplace, ne lie ni ne modifie jamais ton original. Linux n'a pas l'anneau Option/Alt (sous Wayland, une application ne peut pas lire une touche pressée pendant qu'une autre a le focus). Ajoute plutôt les niveaux à un anneau dans le Ring Workshop.

<a id="transcribe"></a>

### Transcribe

Dépose un cours, une réunion, un message vocal WhatsApp ou une vidéo sur **Music → Transcribe** (ou **Video → Tools → Subtitles**) et flipfile écrit ce qui a été dit, dans la langue parlée.

- **Sous-titres** : **SRT**, **VTT** ou **ASS**, nommés comme la vidéo (`lecture.mp4` → `lecture.srt`) pour que les lecteurs les chargent tout seuls. Une phrase par sous-titre, les longues coupées après une virgule, jamais plus de deux lignes ni de 7 secondes.
- **Paroles synchronisées** : **LRC** pour les lecteurs de musique, une ligne par phrase (`song.mp3` → `song.lrc`).
- **Et tes fichiers de sous-titres** : dépose un `.srt`, `.vtt`, `.ass`, `.ssa`, `.lrc` ou un `.sbv` de YouTube sur le même anneau et il est converti, pas transcrit, avec ses retours à la ligne et son italique. Il lit l'UTF-8, l'UTF-16 et les anciens encodages de Windows.
- **Transcription** : **TXT**, **Word** ou **Markdown**, en paragraphes courts horodatés à environ un tiers de seconde de leur premier mot (`meeting_transcript.docx`).
- **Seulement la parole** : le silence, la musique et le bruit sont retirés d'abord (Silero VAD), pour qu'une minute calme ou une chanson ne devienne jamais des phrases inventées.
- **N'importe quel enregistrement** : MP3, M4A, WAV, FLAC, OGG, messages vocaux Opus, AIFF, CAF et le son de MP4, MOV, MKV et WebM sont lus par flipfile lui-même ; les autres formats passent par ton système ou `ffmpeg`. Jusqu'à 5 heures.
- **99 langues**, détectées automatiquement : indonésien, anglais, javanais, malais, japonais et plus. Il écrit ce qu'il entend, donc les noms et les termes techniques peuvent ressortir épelés à l'oreille.
- **Puis l'essentiel** : sur un Mac avec Apple Intelligence, dépose un enregistrement sur **AI ✦** pour obtenir transcription et résumé en une fois.
- **Privé et rapide** : le modèle `small` de [Whisper](https://github.com/openai/whisper) d'OpenAI (environ 190 MB, livré avec flipfile) tourne avec [whisper.cpp](https://github.com/ggml-org/whisper.cpp) sur le GPU des Mac Apple Silicon et sur le processeur ailleurs. Le cercle affiche la progression.

<sub>macOS 13 Ventura ou plus récent, Windows 10 ou plus récent, Linux (avec un processeur x86-64 compatible AVX2, de 2013 ou plus récent).</sub>

<a id="ai-upscale"></a>

### AI Upscale

Dépose une image sur **Upscale** (*Photo → Tools*) et choisis le type. Une photo et du texte ont besoin de choses opposées : une photo veut que l'on invente des détails, le texte ne doit jamais avoir une lettre inventée. Il y a donc trois types :

- **Photo 2× · 4×** : ta photo, plus grande *et* plus belle, aux couleurs de ta propre photo.
  - **Tes couleurs, un peu plus vives** : les couleurs sont celles de ta photo. Les teintes ternes gagnent un peu de vie et toute l'image un peu de clarté, sans jamais changer de teinte.
  - **Net et naturel de près** : un mélange de [Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN) x4plus et [4xNomos8kSC](https://github.com/Phhofm/models/releases/tag/4xNomos8kSC) (un x4plus réentraîné sur de vraies photos). Le feuillage, le tissu et la peau restent nets et photographiques en zoomant, les artefacts JPEG disparaissent, et une photo un peu floue devient plus nette.
  - **Des visages en HD** : chaque visage est repéré (Vision sur Mac, [YuNet](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet) ailleurs) et redessiné par [4xFaceUpSharpLDAT](https://github.com/Phhofm/models/releases/tag/4xFaceUpDAT_Series) : yeux, cils, sourcils, cheveux et peau nets, avec les lunettes, les accessoires et ses traits intacts. Les petits visages ou abîmés sont d'abord restaurés par [RestoreFormer++](https://github.com/wzhouxiff/RestoreFormerPlusPlus).
- **Text 2× · 4×** : documents, captures d'écran, discussions et affiches. Il lit le texte (Vision sur Mac, l'OCR intégré sur Windows) et **retape** chaque mot sûr, net, dans la police, la taille, la graisse et la couleur d'encre les plus proches, sur le vrai fond de l'image (la ligne bleue d'un tableau reste bleue). Le grain JPEG est d'abord nettoyé ([FBCNN](https://github.com/jiaxi-jiang/FBCNN)) et les formes et filets sont agrandis fidèlement. Un mot n'est retapé que si deux lectures concordent et qu'il est réel (ou un nombre, une date, une adresse). Les mots incertains, le lettrage décoratif et le texte minuscule gardent leurs propres pixels, rendus plus nets ; il n'invente jamais un mot.
- **Plain 2× · 4×** : seulement plus grand, avec les textures et les visages, sans jamais changer une couleur.

Pour coloriser une photo en noir et blanc ou sépia, dépose-la sur **Colorize** (*Photo → Tools*). [DDColor](https://github.com/piddnad/DDColor) ajoute les couleurs, tandis que la lumière, les ombres et les détails restent ceux de la photo. Une photo déjà en couleur est laissée telle quelle.

Le résultat garde son format (`photo_2x.jpg` reste JPG, `logo_4x.png` garde sa transparence) jusqu'à **200 MP**, et tourne sur ton matériel : le Neural Engine et le GPU d'un Mac, tout GPU DirectX 12 sous Windows (DirectML), le processeur sous Linux.

Upscale Photo dessine des détails plausibles ; il ne retrouve pas ce que l'appareil n'a jamais capturé. Upscale Text retape les mots, donc la police est l'open font ou la police système la plus proche, pas forcément l'originale.

<sub>Upscale Text retape les mots sur macOS et Windows. Sous Linux (pas encore d'OCR système), il agrandit et nettoie le texte fidèlement.</sub>

<a id="ai-summary"></a>

### AI Summary

Pas le temps de lire un rapport de 40 pages ? Dépose-le sur **AI ✦** dans le hall. Un panneau de verre s'ouvre à côté du cercle et **Apple Intelligence** l'explique sur place : quel genre de document c'est, un titre, la chose la plus importante, les points clés, les chiffres qui comptent (montants, dates, échéances), les tâches avec qui fait quoi et quand, et les sujets.

- **N'importe quel document** : PDF, Word, PowerPoint, Excel, Markdown, pages web, livres numériques, scans et photos de texte, et même enregistrements et vidéos (transcrits d'abord).
- **Même les longs** : il lit morceau par morceau et montre ses notes au fil de l'eau. Pour un livre, il se concentre d'abord sur les passages les plus importants.
- **Pose tes questions** : tape une question, ou touche une question suggérée, et la réponse vient du document lui-même (ou il te dit honnêtement que le document ne le dit pas).
- **Dans ta langue** : écrit dans la langue du document, traduit dans la langue de ton Mac en un clic, et retour.
- **Garde-le** : copie-le (`⌘C`) ou enregistre-le à côté du fichier sous `name_summary.md` (`⌘S`).

<sub>Nécessite un Mac Apple Silicon avec macOS 26 ou plus récent et Apple Intelligence activé. Ailleurs, la tranche n'apparaît tout simplement pas.</sub>

<a id="office-word-excel-powerpoint"></a>

### Office : Word, Excel, PowerPoint

<img align="right" src="docs/media/excel-to-pdf.webp" width="44%" alt="Un compte de résultat imprimé depuis Excel par flipfile, avec format comptable en roupies et totaux soulignés deux fois">

- **Word → PDF** avec la même pagination que Word, et **PDF → Word** modifiable (vrais tableaux, colonnes, en-têtes, pieds de page, numéros de page automatiques).
- **Excel → PDF** comme Excel l'imprime : mise en page, lignes de titre répétées, cellules fusionnées, logos, et **les chiffres comme Excel les affiche**, y compris les formats comptables et en roupies, avec les séparateurs de ta région.
- **PowerPoint → PDF / images / document Word** avec les notes de l'orateur, et **n'importe quoi → PowerPoint** : PDF, photos, documents et tableaux deviennent des diapositives.
- **Fusionner des PDF** : dépose plusieurs PDF (et des photos, si tu veux) sur **PDF** pour obtenir un seul PDF dans l'ordre où tu les as déposés. Les pages sont copiées telles quelles, le texte reste donc du texte, et une photo devient une page à la taille des documents qui l'entourent.
- **WORD OCR** : un document scanné ou une photo devient un Word modifiable, lu par la reconnaissance de texte de ton ordinateur. Le scan reste derrière le texte, donc tampons et signatures restent visibles.
- **Documents et données** : Markdown, TXT, HTML, RTF, EPUB, ODT ; Excel, CSV, TSV, JSON, YAML, XML, SQL et tableaux Markdown dans tous les sens.
- **Outils PDF** (Office → PDF) : **Split** chaque page en son propre PDF, **Rotate** toutes les pages de 90 degrés (le reste du fichier ne change pas), **Images** pour extraire ses images (une photo sort telle quelle, le JPEG stocké dans le PDF, et un logo présent sur chaque page n'est enregistré qu'une fois), et **Unlock** pour retirer les restrictions d'un PDF qui s'ouvre librement mais interdit l'impression ou la copie. Un PDF qui demande un mot de passe pour s'ouvrir reste verrouillé. Plusieurs PDF déposés sur **PDF** sont fusionnés avec leurs formulaires à remplir et leurs signets.
- **Searchable** (Office → PDF) : un PDF scanné ou une photo de document devient un PDF où tu peux chercher, sélectionner et copier le texte. Les mots lus par la reconnaissance de texte de ton ordinateur sont écrits de façon invisible sur le scan, la page reste donc exactement la même *(macOS et Windows)*.
- **Numbers** et **Watermark** (Office → PDF) : des numéros de page en bas de chaque page, ou le mot de ton choix (« CONFIDENTIEL », « BROUILLON ») en léger filigrane semi-transparent sur chaque page. Les deux restent à l'endroit, même sur une page pivotée.
- **Pages** (Office → PDF) : les pages du PDF s'ouvrent dans une carte à côté du cercle. Glisse-les pour les réordonner, fais-en pivoter, supprimes-en, et enregistre un nouveau PDF à côté de l'original. Chaque page reste intacte, avec son texte, ses liens et ses champs de formulaire.

Si Microsoft Office ou LibreOffice est installé, flipfile s'en sert ; sinon, son propre moteur (basé sur [Typst](https://typst.app) et PDFium) fait le travail. **Rien à installer dans les deux cas.** [Les moteurs en détail (en anglais) ↓](README.md#office-in-detail)

<br clear="right">

<a id="photos"></a>

### Photos

- **20 formats** en lecture et écriture : JPG, PNG, WebP, HEIC, AVIF, JPEG XL, TIFF, BMP, GIF, ICO, ICNS, TGA, EXR, HDR, QOI, PPM, SVG ; lit PSD, JPEG 2000 et camera RAW.
- **Remove BG** *(macOS 14+)* : macOS Vision détoure le sujet hors ligne et en fait un PNG transparent.
- **Compression vers une taille** (1 MB · 500 KB · 200 KB · 100 KB) ou **sans perte**, **transformations** (rotation, miroir, niveaux de gris), **Square 1:1** (ajoute un fond : blanc pour JPG/BMP, transparent sinon), **GIF animé** à partir de plusieurs photos, **Slides** à partir de photos, et **Clean EXIF** (retire le GPS et les infos de l'appareil ; JPG et PNG sans perte de qualité).
- **Les animations restent animées** : un GIF, WebP ou PNG animé converti en GIF, WEBP ou PNG garde toutes ses images et leur timing (un GIF animé en WebP ne fait souvent plus qu'une fraction de sa taille ; le PNG devient APNG).
- **Des couleurs justes** : les photos en Display P3 (iPhone, captures d'écran de Mac) sont converties en sRGB pour avoir la même allure partout.

<a id="photo-editor"></a>

### Photo Editor

Dépose une photo sur **Edit** (dans l'anneau *Photo*) et elle s'ouvre dans une carte à côté du cercle.

- **Adjust** : luminosité, contraste, saturation et température, avec des pistes qui montrent l'effet de chacun. Double-clique sur un curseur pour le réinitialiser.
- **Looks** : Vivid, Bright, Warm, Cool, Dramatic, Fade, Mono et Noir, chacun prévisualisé sur ta photo. Un look règle les curseurs, tu peux donc l'affiner ensuite.
- **Crop & Rotate** : glisse les coins ou verrouille un format (Square, 4:5, 3:4, 2:3, 9:16, 4:3, 3:2, 16:9, l'original). Le cadre suit tes rotations et tes miroirs.
- **Resize** : une largeur ou une hauteur exacte, 75 / 50 / 25 %, ou un grand côté (3840 · 2560 · 1920 · 1280 · 1080 px). La photo à l'écran rétrécit avec la nouvelle taille, et elle n'est jamais agrandie.
- **Undo / redo** (<kbd>⌘ Z</kbd> / <kbd>⇧ ⌘ Z</kbd>, sur Windows et Linux <kbd>Ctrl Z</kbd> / <kbd>Ctrl Y</kbd>), maintiens <kbd>\\</kbd> ou **Hold to compare** pour voir l'avant, et **Cancel** demande avant de jeter tes modifications.
- **Save** écrit `photo_edited.jpg` à côté de l'original, en pleine résolution et dans son propre format (HEIC, PNG avec transparence, WebP, etc. ; camera RAW et PSD en JPG). Le cercle affiche **Saved** ; clique dessus pour voir le fichier. <kbd>⌘ S</kbd> / <kbd>Ctrl S</kbd> enregistre et te laisse continuer.
- **S · M · L** et la poignée d'angle redimensionnent l'éditeur, qui se souvient de sa taille.

L'aperçu est calculé exactement comme la photo enregistrée : ce que tu vois est ce que tu obtiens.

<a id="video--audio"></a>

### Vidéo et audio

- **Vidéo** : MP4, MOV, WEBM, MKV, AVI, FLV, **clips GIF** ; **Mute**, **extraction audio**, **1080p / 720p**, **Compress** et **Subtitles**.
- **Audio** : MP3, WAV, M4A (AAC), FLAC, OGG, AIFF, OPUS, AAC, CAF, ALAC, WMA. Dépose une vidéo sur n'importe quel format audio pour récupérer sa piste son.
- **Intégré là où ton système le permet** : avec `ffmpeg` installé, il est utilisé (tous les formats et outils). Sans lui, macOS gère tout seul WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF, MP4, MOV ainsi que Mute, 1080p, 720p et Compress ; Windows gère MP4, Mute, 1080p, 720p et Compress. Le reste des conversions audio sous Windows, et la vidéo et l'audio sous Linux, demandent `ffmpeg`.

<a id="archives"></a>

### Archives

Dépose des fichiers ou des dossiers entiers sur **Files** dans le hall.

- **Rassembler** : **ZIP**, **7Z**, **TAR.GZ**, et dans **More** TAR, TAR.XZ, TAR.ZST et TAR.BZ2. Tout ce que tu déposes va dans une seule archive à côté : `Photos.zip` pour un dossier, `report.zip` pour un fichier, `Archive.zip` pour plusieurs. Les dossiers, dates de modification, permissions et liens sont conservés ; `.DS_Store` et `Thumbs.db` sont laissés de côté. Le ZIP compresse chaque fichier sur son propre cœur et stocke tels quels les fichiers déjà compressés comme les photos et vidéos ; le 7Z utilise LZMA2 sur tous les cœurs.
- **Extraire** : ZIP (y compris Deflate64, BZip2, LZMA, XZ et Zstandard), 7Z, TAR, TAR.GZ, TAR.XZ, TAR.ZST, TAR.BZ2, TAR.LZ et les `.gz`, `.xz`, `.zst` et `.bz2` seuls sont lus par flipfile lui-même ; RAR, ISO, CAB, XAR, CPIO et DEB s'ouvrent avec l'extracteur intégré à ton système (macOS, et Windows 11 pour RAR). Une archive qui contient un seul fichier ou dossier le donne tel quel ; sinon le contenu va dans un dossier nommé d'après l'archive.
- **Convertir** : dépose une archive sur un autre format d'archive pour la changer, contenu identique (`photos.rar` → `photos.zip`).
- **Mot de passe** : **ZIP · password** (anneau Files) et **7Z · password** (dans More) chiffrent ce que tu déposes avec AES-256, et le 7Z cache aussi les noms de fichiers. flipfile demande le mot de passe deux fois et ne l'enregistre jamais. Une archive déposée là devient une copie chiffrée (`photos_locked.zip`). **Extract** demande le mot de passe d'un ZIP ou 7Z chiffré, et redemande s'il est faux. Ton destinataire ouvre un ZIP AES avec flipfile, 7-Zip, WinRAR ou Keka ; l'extracteur intégré de macOS et des anciens Windows ne lit que l'ancien chiffrement ZipCrypto.
- **Sûr avec n'importe quel téléchargement** : il n'écrit jamais en dehors du dossier d'extraction (pas de « zip slip »), écarte les liens qui pointent en dehors, arrête une archive qui remplirait ton disque, et ne laisse rien à moitié extrait en cas d'échec. Une archive protégée par mot de passe est signalée comme telle.

<a id="fonts"></a>

### Polices

**Files → Fonts** transforme une police de bureau en police web et inversement : **WOFF2** (la plus petite, pour les sites), **WOFF**, ou **TTF/OTF** pour l'installer. Les contours TrueType sont réécrits à la manière native de WOFF2 (la même transformation que l'encodeur de Google), donc un TTF de 400 KB fait généralement environ 140 KB. Chaque table revient inchangée, donc le hinting, le crénage, les axes variables et les glyphes en couleur restent intacts. Le format de bureau dépend des contours de la police : `.ttf` pour TrueType, `.otf` pour PostScript (CFF). Les collections de polices (`.ttc`) ne sont pas converties.

<a id="make-it-yours"></a>

### Fais-le à ton goût

- **Ring Workshop** (<kbd>⌘ ,</kbd> / <kbd>Ctrl ,</kbd>) : réorganise chaque anneau ou passe à un **Direct Ring** plat de 3 à 10 emplacements qui s'ouvre instantanément. Des profils intégrés (*Designer & Web*, *Developer & Data*, *Office & Docs*, *Creator & Media*) et les tiens.
- **Colle** des images ou des fichiers copiés avec <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd>. **Affiche ou masque** flipfile de n'importe où avec <kbd>⌘ ⇧ K</kbd> / <kbd>Ctrl ⇧ K</kbd>.
- **Barre des menus / zone de notification** : **Keep on Top** (garde le cercle au-dessus des autres fenêtres), **Show in Dock** (macOS), conversions récentes, **Undo** (les résultats vont à la corbeille, tu peux donc les récupérer), et taille et qualité par défaut.
- **Mises à jour en un clic**, signées et vérifiées, depuis l'application.
- **Verre natif** : Liquid Glass transparent sur macOS 26, avec des thèmes de couleur pour le Ring Workshop ; sur Windows et Linux un cercle presque opaque, pour que ses libellés restent lisibles au-dessus de n'importe quelle fenêtre.

<br>

<a id="download"></a>

## Télécharger

Prends la dernière version sur **[Releases](https://github.com/wcksnrdn/flipfile/releases/latest)** (environ 600 MB, jusqu'à 700 MB sous Linux : les modèles d'IA pour l'agrandissement, la colorisation et la transcription en font l'essentiel).

| Ton ordinateur | Installe avec |
|---|---|
| **macOS** (Apple Silicon et Intel) | `brew install wcksnrdn/tap/flipfile` |
| **Windows** 10 / 11 | `winget install wcksnrdn.flipfile` · ou `flipfile_x.y.z_x64-setup.exe` |
| Mac avec Apple Silicon (M1–M4) | `flipfile_x.y.z_aarch64.dmg` |
| Mac avec Intel | `flipfile_x.y.z_x64.dmg` |
| **Linux** | Debian/Ubuntu `.deb` · Fedora `.rpm` · n'importe quelle distribution `.AppImage` |

Ou installe-le en une ligne :

```bash
# macOS & Linux
curl -fsSL https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.sh | sh
```

```powershell
# Windows 10 / 11 (PowerShell)
irm https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.ps1 | iex
```

<details>
<summary><b>Premier lancement : si tu vois « can't be verified » ou « Windows protected your PC »</b></summary>

flipfile n'est pas encore notarié par Apple ni signé pour Windows (il faut des certificats payants), donc le premier lancement demande un clic de plus :

- **macOS** : ouvre flipfile, clique sur **Done**, puis sur **Open Anyway** dans **System Settings → Privacy & Security**. Une seule fois.
- **Windows** : clique sur **More info → Run anyway**.
- **Linux** : `sudo apt install ./flipfile_*.deb`, `sudo dnf install ./flipfile-*.rpm`, ou `chmod +x` sur l'AppImage puis lance-le.

</details>

<details>
<summary><b>Vérifie ton téléchargement</b></summary>

Les avertissements ci-dessus signifient qu'il n'y a pas encore de certificat payant, pas qu'un problème a été détecté. Tu peux vérifier le fichier toi-même :

- **Provenance du build** : chaque installateur est compilé par GitHub Actions à partir du commit tagué et livré avec une attestation signée. `gh attestation verify flipfile_x.y.z_aarch64.dmg --repo wcksnrdn/flipfile` affiche le workflow et le commit qui l'ont produit, et échoue si le fichier a été modifié.
- **Sommes de contrôle** : compare avec `SHA256SUMS.txt` de la page de la version, via `shasum -a 256 -c SHA256SUMS.txt --ignore-missing` (Windows : `certutil -hashfile <file> SHA256`).
- **Test hors ligne** : coupe le Wi-Fi ; toutes les fonctions marchent encore.

Plus de détails dans [SECURITY.md](SECURITY.md#verify-your-download) (en anglais).

</details>

<br>

<a id="how-to-use"></a>

## Utilisation

1. **Glisse** un fichier sur le cercle de verre. Le **hall** s'ouvre autour : **Photo · Office · Video · Music · Files** (plus **AI ✦** sur un Mac avec Apple Intelligence).
2. **Vise** une pièce pour y entrer, puis vise un format ou un outil. La tranche **Back ‹** est là d'où tu viens, revenir n'est donc qu'un petit geste.
3. **Lâche.** Le résultat apparaît à côté de l'original. Clique sur le cercle pour l'ouvrir.

Maintiens <kbd>⌥ Option</kbd> / <kbd>Alt</kbd> pendant le glisser pour obtenir à la place les **niveaux de compression** et les préréglages de taille.

<details>
<summary><b>Tous les anneaux et toutes les tranches</b></summary>

| Anneau | Tranches |
|---|---|
| **Hall** | **Photo** · **Office** · **Video** · **Music** · **Files** · **AI ✦** *(résumé, macOS)* |
| **Photo** | JPG · PNG · WEBP · HEIC · PDF · **Edit** *(Photo Editor)* · **Formats •••** · **Tools ✦** · Back ‹ |
| **Photo → Formats** | AVIF · TIFF · GIF · BMP · ICO *(multi)* · ICNS *(macOS)* · **Pro / 3D •••** · Back ‹ |
| **Photo → Formats → Pro / 3D** | JPEG · TGA *(jeux)* · EXR *(32f HDR)* · HDR *(RGBE)* · QOI *(rapide)* · JXL *(sans perte)* · PPM *(netpbm)* · SVG *(intégré)* · Back ‹ |
| **Photo → Tools** | **Compress** *(vers une taille)* · **Remove BG** *(macOS)* · **Upscale** *(Photo · Text · Plain, 2× / 4×)* · **Colorize** *(noir et blanc)* · **Transform** · **Square 1:1** · **GIF anim** · **Slides** *(pptx)* · **Clean EXIF** · Back ‹ |
| **Photo → Tools → Compress** | Auto · 1 MB max · 500 KB max · 200 KB max · 100 KB max · Lossless · Back ‹ |
| **Photo → Tools → Transform** | Rotate 90° › · Rotate ‹ 90° · Rotate 180° · Flip horiz · Flip vert · B&W gray · Back ‹ |
| **Office** | PDF · WORD *(docx)* · **WORD OCR** · EXCEL *(xlsx)* · **SLIDES** *(pptx)* · CSV · **Docs •••** · **Data •••** · **PDF Tools ✦** · Back ‹ |
| **Office → Docs** | MD · TXT · HTML · RTF · EPUB · ODT · Back ‹ |
| **Office → Data** | JSON · TSV · YAML · XML · SQL *(insert)* · MD *(tableau)* · Back ‹ |
| **Office → PDF Tools** | Split *(pages)* · Rotate *(90° ›)* · Images *(extraire)* · Unlock *(restrictions)* · Searchable *(OCR)* · Numbers · Watermark · Pages *(réordonner)* · Back ‹ |
| **Video** | MP4 · MOV · WEBM · MKV · AVI · **GIF** *(clip)* · **Tools ✦** · Back ‹ |
| **Video → Tools** | **Compress** · **Mute** · **Audio** *(extraire)* · **1080p** · **720p** · FLV · **Subtitles ✦** · Back ‹ |
| **Music** | MP3 · WAV · M4A *(AAC)* · FLAC · OGG · **More •••** · **Transcribe ✦** · Back ‹ |
| **Music → More** | AIFF · OPUS · AAC · CAF · ALAC *(sans perte)* · WMA · Back ‹ |
| **Transcribe** / **Subtitles** | SRT *(sous-titres)* · VTT *(sous-titres web)* · LRC *(paroles)* · ASS *(stylés)* · TXT *(transcription)* · WORD *(transcription)* · MD *(notes)* · Back ‹ |
| **Files** | ZIP · 7Z *(le plus petit)* · TAR.GZ · **Extract** *(décompresser)* · ZIP *(mot de passe)* · **More •••** · **Fonts** · Back ‹ |
| **Files → More** | TAR *(sans compression)* · TAR.XZ *(petit)* · TAR.ZST *(rapide)* · TAR.BZ2 · 7Z *(mot de passe)* · Back ‹ |
| **Files → Fonts** | TTF/OTF *(bureau)* · WOFF *(web)* · WOFF2 *(web, plus petit)* · Back ‹ |
| **Anneau ⌥ / Alt** | **Light** · **Balanced** · **Strong** · **Extreme** · 50% · 1080p · 720p · Original |

Les anneaux ne changent que quand tu *entres* dans une tranche, ils ne font donc jamais d'aller-retour quand ta main s'arrête.

</details>

<details>
<summary><b>Raccourcis clavier</b></summary>

| Raccourci | Action |
|---|---|
| <kbd>⌘ ⇧ K</kbd> / <kbd>Ctrl ⇧ K</kbd> | Afficher / masquer flipfile de n'importe où |
| <kbd>⌘ ,</kbd> / <kbd>Ctrl ,</kbd> | Ouvrir / fermer le Ring Workshop |
| <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd> | Coller une image ou des fichiers copiés |
| <kbd>⌥ Option</kbd> / <kbd>Alt</kbd> *(maintenu en glissant)* | Niveaux de compression avec tailles, préréglages de taille |
| <kbd>Esc</kbd> | Annuler un collage, fermer le Ring Workshop, annuler le Photo Editor |
| <kbd>⌘ Q</kbd> / <kbd>Ctrl Q</kbd> | Quitter |

</details>

<details>
<summary><b>Collage, résultats, zone de notification et taille par défaut</b></summary>

**Coller** : clique sur le cercle, appuie sur <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd>, vise un format et **clique**. Une image copiée est enregistrée dans **Téléchargements** sous `Clipboard 2026-10-20 at 14.03.12.png` ; des fichiers copiés sont convertis à côté de leurs originaux, comme un dépôt. <kbd>Esc</kbd> ou un clic au centre annule.

**Après une conversion** : clique sur le cercle dans les quelques secondes qui suivent pour voir le résultat. Garde le bouton enfoncé et glisse pour placer le cercle où tu veux. Une bulle à côté du cercle explique tout échec, fichier par fichier, et ce qu'une compression a fait gagner et perdre.

**Barre des menus / zone de notification**

| Élément | Ce qu'il fait |
|---|---|
| Show / Hide flipfile | Met la fenêtre au premier plan ou la cache |
| Keep on Top | Garde le cercle au-dessus de tes autres fenêtres |
| Show in Dock | *(macOS)* Décoché, flipfile vit seulement dans la barre des menus, hors du Dock et de Cmd+Tab |
| Ring Workshop… | Personnalise les anneaux, les profils d'espace de travail et, sur macOS, le Ring Look |
| Recent Conversions | Tes 10 derniers résultats ; clique pour en voir un. *Clear History* vide la liste |
| Undo Last Conversion | Met le dernier résultat dans la **corbeille**, tu peux donc encore le récupérer |
| Resize, Quality | Les réglages par défaut de chaque conversion (ci-dessous) |
| Check for Updates… | Cherche une nouvelle version tout de suite |
| Quit flipfile | Ferme l'application |

Sur macOS, l'icône s'adapte aux barres des menus claires et sombres. Sur Windows, un clic gauche affiche ou masque, un clic droit ouvre le menu. Sur Linux, le menu est le seul point d'entrée.

**Taille et qualité par défaut de chaque conversion** (menu de notification) :

| Resize | Quality *(JPG, AVIF, PDF)* |
|---|---|
| Original Size *(par défaut)* | Best (95%) |
| 50% | High (90%) *(par défaut)* |
| Max 3840 px (4K) | Balanced (80%) |
| Max 1920 px (Full HD) | Smaller File (65%) |
| Max 1280 px (HD) | |
| Max 800 px | |

Quand tu les changes, le cercle affiche un petit badge comme `1080p · 80%`. Les images ne sont jamais agrandies. Dépose directement sur un **préréglage de taille** de l'anneau ⌥ / Alt pour redimensionner une photo dans son propre format, ou vise un préréglage, relâche la touche, puis dépose sur un format pour redimensionner *et* convertir à la fois.

</details>

<br>

<a id="supported-formats"></a>

## Formats pris en charge

Plus de **150 formats, outils et conversions**, tous sur ton ordinateur.

<details open>
<summary><b>📸 Photos et images</b></summary>

| Format | Extensions | Lecture | Écriture | Notes |
|---|---|:---:|:---:|---|
| **JPEG / JPG** | `.jpg`, `.jpeg` | ✓ | ✓ | Couleur en pleine résolution en High/Best ; réglé par MS-SSIM aux qualités axées sur la taille |
| **PNG** | `.png` | ✓ | ✓ | Sans perte ; optimisé avec `oxipng` multicœur par Compress et Lossless |
| **WebP** | `.webp` | ✓ | ✓ | Avec perte (suit Quality, réglé pour les captures d'écran) ou sans perte |
| **HEIC / HEIF** | `.heic`, `.heif` | ✓ | ✓ *(macOS)* | Display P3 / sRGB ; encodage matériel sur macOS |
| **AVIF** | `.avif` | ✓ | ✓ | Compression AV1 ; encodeur de macOS, rav1e ailleurs |
| **TIFF** | `.tiff`, `.tif` | ✓ | ✓ | Compression sans perte Deflate avec Compress |
| **BMP** | `.bmp` | ✓ | ✓ | 24 bits sans alpha |
| **GIF** | `.gif` | ✓ | ✓ | Une image ; plusieurs photos → GIF animé |
| **Windows ICO** | `.ico` | ✓ | ✓ | 16 à 256 px dans une icône |
| **Apple ICNS** | `.icns` | — | ✓ | Tailles Retina de 16 à 1024 px |
| **SVG** | `.svg` | — | ✓ | Un SVG qui enveloppe des données PNG sans perte |
| **TGA** | `.tga` | ✓ | ✓ | Textures de jeux et de VFX, 24/32 bits |
| **OpenEXR** | `.exr` | ✓ | ✓ | HDR en virgule flottante 32 bits |
| **Radiance HDR** | `.hdr` | ✓ | ✓ | HDR RGBE |
| **QOI** | `.qoi` | ✓ | ✓ | Sans perte, rapide |
| **JPEG XL** | `.jxl` | ✓ | ✓ | Lit avec et sans perte sur tous les systèmes ; écrit sans perte |
| **Netpbm PPM** | `.ppm` | ✓ | ✓ | Portable Pixmap |
| **Photoshop PSD** | `.psd` | ✓ *(codec du système)* | — | Image aplatie |
| **JPEG 2000** | `.jp2`, `.j2k` | ✓ *(codec du système)* | — | |
| **Camera RAW** | `.dng`, `.cr2`, `.cr3`, `.nef`, `.arw`, `.orf`, `.rw2`, `.raf` | ✓ *(codec du système)* | — | Canon, Nikon, Sony, Apple, Fuji, Olympus, Panasonic |

</details>

<details>
<summary><b>✨ Outils photo</b></summary>

| Outil | Tranche | Ce qu'il fait |
|---|---|---|
| **Niveaux de compression** | Anneau ⌥ / Alt | Light · Balanced · Strong · Extreme, avec la taille avant de lâcher |
| **Compression vers une taille** | `1 MB` · `500 KB` · `200 KB` · `100 KB` | Garanti sous la taille ; baisse la qualité, puis la résolution si nécessaire |
| **Lossless / Auto** | `Lossless` · `Auto` | Pas un pixel de changé avec `oxipng` / WebP sans perte / Deflate, ou plus petit automatiquement |
| **AI Upscale** | `Upscale ›` `Photo` · `Text` · `Plain` (2× / 4×) | Photo : textures et visages, tes couleurs un peu plus vives. Text : lit le texte et le retape net. Plain : seulement plus grand. Même format, jusqu'à 200 MP |
| **AI Colorize** | `Colorize` | Colorise une photo en noir et blanc ou sépia (DDColor), même taille et même format |
| **Suppression d'arrière-plan** | `Remove BG` *(macOS 14+)* | Le sujet en PNG transparent, avec macOS Vision |
| **Transformations** | `Rotate` · `Flip` · `B&W` | Rotation 90°/180°, miroir, niveaux de gris, dans le format du fichier |
| **Square 1:1** | `Square 1:1` | Ajoute un fond pour faire un carré sans recadrer (blanc pour JPG/BMP, transparent sinon) |
| **GIF animé** | `GIF anim` | Plusieurs photos → un GIF en boucle |
| **Slides** | `Slides` | Une photo → une diapositive 16:9 ; plusieurs → une présentation |
| **Retirer les métadonnées** | `Clean EXIF` | Retire EXIF, GPS, XMP, IPTC et commentaires ; JPG et PNG sans perte de qualité, profil de couleur conservé |

</details>

<details>
<summary><b>📄 Documents et Office</b></summary>

| Format | Extensions | Lecture | Écriture | Notes |
|---|---|:---:|:---:|---|
| **PDF** | `.pdf` | ✓ | ✓ | Typst et PDFium intégrés ; → Word modifiable, diapositives, images (200 dpi) ; plusieurs PDF et photos → un PDF fusionné |
| **Word** | `.docx` | ✓ | ✓ | Mise en page, tableaux, styles, images ; → PDF, PPTX, MD, TXT, HTML, RTF, EPUB, ODT |
| **WORD OCR** | scans et photos → `.docx` | ✓ | ✓ | macOS Vision / OCR de Windows ; garde le scan derrière |
| **Ancien Word** | `.doc`, `.dot` | ✓ | — | Quand Word ou LibreOffice est installé |
| **PowerPoint** | `.pptx`, `.ppsx`, `.pptm`, `.potx` | ✓ | ✓ | → PDF, images, document Word, plan ; n'importe quoi → diapositives |
| **Ancien PowerPoint** | `.ppt`, `.pps`, `.pot`, `.odp` | ✓ | — | Via PowerPoint ou LibreOffice (plan `.odp` intégré) |
| **Markdown / TXT / HTML / RTF / EPUB / ODT** | `.md`, `.txt`, `.html`, `.rtf`, `.epub`, `.odt` | ✓ | ✓ | Dans tous les sens, plus → Word, PDF, diapositives |
| **AI Summary** *(macOS)* | tout document, scan ou enregistrement | ✓ | `.md` | Apple Intelligence, sur ce Mac |

</details>

<details>
<summary><b>📊 Tableurs et données</b></summary>

| Format | Extensions | Lecture | Écriture | Notes |
|---|---|:---:|:---:|---|
| **Excel** | `.xlsx`, `.xlsm` | ✓ | ✓ | Chaque feuille imprimée en PDF avec les formats de nombre d'Excel |
| **Ancien Excel et Calc** | `.xls`, `.xlt`, `.ods` | ✓ | — | Via Excel ou LibreOffice |
| **CSV / TSV** | `.csv`, `.tsv`, `.tab` | ✓ | ✓ | Séparateur détecté automatiquement ; garde les zéros en tête |
| **JSON / YAML / XML** | `.json`, `.yaml`, `.yml`, `.xml` | ✓ | ✓ | Enregistrements ⇄ tableau |
| **SQL** | `.sql` | — | ✓ | `CREATE TABLE` + `INSERT INTO` depuis n'importe quel tableau |
| **Tableau Markdown** | `.md` | ✓ | ✓ | Style GitHub |

</details>

<details>
<summary><b>🎬 Vidéo, 🎵 audio et 🎙️ parole</b></summary>

| Format / outil | Lecture | Écriture | Notes |
|---|:---:|:---:|---|
| **MP4** (H.264 + AAC), **MOV**, **WEBM** (VP9 + Opus), **MKV**, **AVI**, **FLV** | ✓ | ✓ | |
| **Clip GIF** | ✓ | ✓ | 12 fps, réduit avec Lanczos |
| **Compress** (niveaux ou Video → Tools), **Mute**, **extraction audio**, **1080p**, **720p** | ✓ | ✓ | Mute et Compress intégrés sur macOS et Windows |
| **MP3**, **WAV**, **M4A (AAC)**, **FLAC**, **OGG**, **AIFF**, **OPUS**, **AAC**, **CAF**, **ALAC**, **WMA** | ✓ | ✓ | Dépose une vidéo pour extraire son audio |
| **Sous-titres / transcription** | enregistrements et vidéos | SRT · VTT · ASS · LRC · SBV · TXT · DOCX · MD | Whisper `small`, 99 langues |
| **Fichiers de sous-titres** | SRT · VTT · ASS/SSA · LRC · SBV | SRT · VTT · ASS · LRC · SBV · TXT · DOCX · MD | Convertis, pas transcrits |

*Avec `ffmpeg` installé, il est utilisé (tous les formats et outils). Sans lui : macOS gère WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF, MP4, MOV, Mute, 1080p, 720p et Compress, et Windows MP4, Mute, 1080p, 720p et Compress. Linux a besoin de `ffmpeg` pour la vidéo et l'audio. Les sous-titres et transcriptions lisent eux-mêmes l'audio sur tous les systèmes.*

</details>

<details>
<summary><b>🗂️ Archives</b></summary>

| Format | Extensions | Lecture | Écriture | Notes |
|---|---|:---:|:---:|---|
| **ZIP** | `.zip`, `.zipx` | ✓ | ✓ | Deflate sur tous les cœurs ; lit Deflate64, BZip2, LZMA, XZ, Zstandard, PPMd |
| **7-Zip** | `.7z` | ✓ | ✓ | LZMA2, solide, tous les cœurs ; lit LZMA, BZip2, Deflate, PPMd, Zstandard |
| **TAR** | `.tar` | ✓ | ✓ | GNU et POSIX, noms longs, liens |
| **TAR.GZ / .XZ / .ZST / .BZ2 / .LZ** | `.tar.gz`, `.tgz`, `.tar.xz`, `.txz`, `.tar.zst`, `.tar.bz2`, `.tar.lz` | ✓ | ✓ *(sauf LZ)* | XZ et Zstandard sur tous les cœurs |
| **Fichiers compressés seuls** | `.gz`, `.xz`, `.zst`, `.bz2`, `.lz` | ✓ | — | `server.log.gz` → `server.log` |
| **RAR, ISO, CAB, XAR, CPIO, DEB, .Z** | `.rar`, `.iso`, `.cab`, … | ✓ | — | Via l'extracteur de ton système (bsdtar) ; RAR sur macOS et Windows 11 |
| **Polices** | `.ttf`, `.otf`, `.woff`, `.woff2` | ✓ | ✓ | WOFF2 avec transformation glyf, tables intactes |

</details>

<details>
<summary><b>Où arrivent les résultats</b></summary>

flipfile n'**écrase jamais** un fichier ; si un nom est pris, il ajoute `_2`, `_3`…

| Action | Résultat |
|---|---|
| Convertir `photo.png` en JPG | `photo_converted.jpg` à côté de l'original |
| Plusieurs images ou PDF → PDF / plusieurs images → PowerPoint | `firstfile_merged.pdf` / `firstimage_merged.pptx` |
| Word / Excel / PowerPoint → PDF | `report_converted.pdf` |
| PDF → Word | `report_converted.docx` |
| PDF ou Word de plusieurs pages → PNG | un dossier `document_pages/` avec `page-01.png` … |
| Niveau de compression, vers une taille, sans perte | `photo_compressed.jpg` · `photo_200kb.jpg` · `photo_lossless.png` |
| AI upscale | `photo_2x.jpg` / `photo_4x.jpg` |
| Supprimer l'arrière-plan / retirer les métadonnées | `photo_nobg.png` / `photo_clean.jpg` |
| Rotation / miroir / niveaux de gris / carré | `photo_rotated.jpg` · `photo_flipped.jpg` · `photo_grayscale.jpg` · `photo_square.jpg` |
| Plusieurs images → GIF animé | `firstimage_animated.gif` |
| Vidéo → GIF / Mute / 1080p | `clip_animated.gif` · `clip_muted.mp4` · `clip_1080p.mp4` |
| Transcribe → SRT / VTT / TXT / Word / MD | `clip.srt` · `clip.vtt` · `clip_transcript.txt` · `clip_transcript.docx` · `clip_transcript.md` |
| AI Summary | `report_summary.md` |
| Files → ZIP / 7Z / TAR.GZ | `Photos.zip` (un dossier) · `report.zip` (un fichier) · `Archive.zip` (plusieurs) |
| Extract | le fichier ou dossier de l'archive, ou un dossier au nom de l'archive |
| PDF → Split / Rotate / Images / Unlock | dossier `report_pages/` · `report_rotated.pdf` · dossier `report_images/` · `report_unlocked.pdf` |
| Police → WOFF2 / WOFF / TTF | `Brand.woff2` · `Brand.woff` · `Brand.ttf`, même nom, à côté |
| Fichier de sous-titres → un autre | `film.vtt` · `film.ass` · `film.lrc` · `film_transcript.txt` |
| Image collée du presse-papiers | `~/Downloads/Clipboard 2026-10-20 at 14.03.12.png` |

</details>

<details>
<summary><b>Notes par système</b></summary>

| | macOS | Windows | Linux |
|---|---|---|---|
| Lecture HEIC / AVIF | Intégrée (ImageIO) | **HEIF Image Extensions** gratuites du Microsoft Store (plus **AV1 Video Extension** pour l'AVIF) ; flipfile te prévient s'il en manque une | Non prise en charge |
| Écriture HEIC | ✓ | — | — |
| Anneau de compression ⌥ / Alt | ✓ | ✓ | Préréglages dans le menu de notification |
| Vidéo sans `ffmpeg` | MP4, MOV, Mute, 1080p, 720p, Compress | MP4, Mute, 1080p, 720p, Compress | Demande `ffmpeg` |
| Audio sans `ffmpeg` | WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF | Niveaux de compression seulement | Demande `ffmpeg` |
| Remove BG | macOS 14+ | — | — |
| WORD OCR | Vision | Windows.Media.Ocr | — |
| AI Summary | macOS 26 + Apple Intelligence | — | — |
| AI Upscale | Neural Engine + GPU | GPU DirectX 12 (DirectML) | CPU |
| Texte retapé par Upscale Text | Vision OCR | Windows.Media.Ocr | — (agrandi fidèlement) |
| Transcribe | GPU sur Apple Silicon | CPU | CPU (AVX2) |
| Effet de verre | Liquid Glass natif (macOS 26+), flou avant | Presque opaque (CSS) | Presque opaque (CSS) |

</details>

<br>

<a id="privacy--security"></a>

## Confidentialité et sécurité

flipfile fonctionne **hors ligne**. Tes fichiers ne quittent jamais ton ordinateur : pas de compte, pas de télémétrie. Le seul appel réseau automatique est la recherche de mises à jour, qui lit `latest.json` dans les GitHub Releases de ce dépôt et n'envoie rien sur toi ni sur tes fichiers ; une mise à jour ne s'installe que si elle porte la signature du mainteneur. À part cela, seul le modèle de traduction de Translate est téléchargé depuis Hugging Face, si tu le demandes dans le Ring Workshop. Les résumés IA sont écrits par le modèle **sur l'appareil** d'Apple Intelligence, et la transcription et l'agrandissement tournent avec des modèles intégrés, donc rien n'est envoyé là non plus.

<details>
<summary><b>Ce qui est enregistré, en détail</b></summary>

Deux petits fichiers dans le dossier de données de l'application :

| Fichier | Contenu |
|---|---|
| `history.json` | Les chemins de tes 50 dernières conversions (pour *Recent Conversions* et *Undo*) |
| `settings.json` | Tes choix de Resize et Quality, Keep on Top et Show in Dock |

| Système | Dossier de données de l'application |
|---|---|
| macOS | `~/Library/Application Support/com.satria.flipfile/` |
| Windows | `%APPDATA%\com.satria.flipfile\` |
| Linux | `~/.local/share/com.satria.flipfile/` |

La disposition du Ring Workshop, les profils d'espace de travail et le Ring Look sont enregistrés dans le stockage propre de la fenêtre de l'application (`localStorage`) sur ton ordinateur. Les images collées depuis le presse-papiers sont d'abord écrites dans le dossier de cache de l'application ; cette copie est remplacée au collage suivant et effacée à chaque lancement. *Clear History* dans le menu de notification vide `history.json`. Un fichier glissé au-dessus de la fenêtre peut être lu pour estimer sa taille compressée, mais il n'est ni converti ni rien n'est écrit à côté tant que tu ne l'as pas déposé.

</details>

<details>
<summary><b>La sécurité, couche par couche</b></summary>

flipfile ouvre des fichiers de n'importe où, il est donc construit pour rester sûr même si une couche cède.

| Couche | Protection |
|---|---|
| **Content Security Policy** (`tauri.conf.json`) | L'interface ne peut exécuter que les fichiers de scripts, de styles et de polices de l'application. Pas de `eval`, pas de scripts ni de gestionnaires d'événements en ligne, pas d'images, de frames ou d'appels réseau extérieurs. `default-src 'none'`. |
| **CSP du serveur de dev** (`vite.config.ts`) | `tauri dev` reçoit la même politique depuis le serveur de dev de Vite (sauf les scripts et styles en ligne dont le rechargement à chaud a besoin). |
| **Prototypes gelés** | `freezePrototype` bloque les attaques par pollution de prototype dans la webview. |
| **Capacités minimales** (`capabilities/`) | L'interface peut seulement écouter des événements, lire le facteur de zoom, déplacer sa fenêtre, montrer un fichier et appeler les commandes de flipfile. Le panneau de résumé et la bulle de notification ne peuvent faire que leur propre travail. Tout le reste est refusé. |
| **Les commandes de l'application aussi sous ACL** (`build.rs`) | Les commandes de flipfile sont déclarées dans un `AppManifest`, donc les capacités s'y appliquent comme aux commandes des plugins. |
| **Seulement les fichiers que tu as accordés** (`src-tauri/src/state/grants.rs`) | Le backend ne convertit que les fichiers que tu as vraiment déposés ou collés, enregistrés depuis l'événement natif avant que l'interface les reçoive. Le dossier de sortie est choisi en Rust, pas par l'interface. |
| **Entrées vérifiées** | Les noms des images collées sont assainis ; les valeurs de position et de taille de fenêtre sont contrôlées. |
| **Décodage sûr en mémoire** | Les images sont décodées en Rust ; HEIC/AVIF par le système ; les PDF par PDFium, épinglé à une version connue. |
| **Téléchargements épinglés** (`scripts/fetch-*.mjs`) | PDFium, les modèles d'IA et ONNX Runtime sont épinglés par SHA-256 et revérifiés à chaque build ; une différence arrête le build. |
| **Applications Office lancées sûrement** (`src-tauri/src/office/apps.rs`) | Les chemins sont passés en arguments, jamais insérés dans le texte d'un script. Chaque exécution a une limite de temps, et LibreOffice utilise un profil temporaire à lui. Les documents Word sont lus avec des limites de taille (contre les bombes zip), les liens externes ne sont jamais suivis, et le texte est échappé avant la mise en page. |
| **IA dans un processus séparé** (`src-tauri/intelligence/main.swift`) | Apple Intelligence tourne dans un petit assistant, `flipfile-ai`, qui ne reçoit que le texte du document. Si le modèle se bloque ou plante, l'application n'est pas emportée. |
| **Hors ligne** | Pas de télémétrie, pas de contenu externe ; la webview ne peut parler qu'à l'application elle-même. |

Télécharge flipfile **uniquement depuis les GitHub Releases de ce dépôt** (ou via le tap Homebrew et Winget, qui y pointent). Signale les failles comme décrit dans [SECURITY.md](SECURITY.md), pas dans une issue publique.

</details>

<br>

<a id="faq"></a>

## FAQ

<details>
<summary><b>flipfile est-il vraiment gratuit ?</b></summary>

Oui. Open source sous licence MIT : pas d'essai, pas de version Pro, pas de filigrane, pas de compte.

</details>

<details>
<summary><b>Mes fichiers sont-ils envoyés quelque part ?</b></summary>

Non. Conversion, compression, agrandissement, transcription et résumés se font tous sur ton ordinateur. Coupe le Wi-Fi et tout fonctionne encore. Le seul appel réseau automatique est la recherche de mises à jour sur GitHub Releases. Un modèle de traduction n'est téléchargé depuis Hugging Face que si tu le demandes dans le Ring Workshop.

</details>

<details>
<summary><b>Pourquoi le téléchargement fait-il environ 600 MB ?</b></summary>

Il contient les modèles d'IA, pour que rien ne doive être téléchargé plus tard ni envoyé à un serveur : Whisper pour la transcription (environ 190 MB), l'agrandissement et la restauration des visages (environ 140 MB), et Upscale Photo, Upscale Text (avec les open fonts qu'il utilise pour retaper) et Colorize (environ 300 MB). Il contient aussi PDFium et Typst, le moteur de mise en page des documents Office. Sur Windows et Linux, il inclut aussi ONNX Runtime.

</details>

<details>
<summary><b>Ai-je besoin de Microsoft Office, LibreOffice ou ffmpeg ?</b></summary>

Pas pour les documents : flipfile a son propre moteur pour Word, Excel et PowerPoint (les anciens `.doc`/`.xls`/`.ppt` demandent Office ou LibreOffice). Pour la vidéo et l'audio, ça dépend du système : macOS gère tout seul les formats courants, Windows gère MP4, Mute, 1080p, 720p et Compress, et Linux a besoin de `ffmpeg` (`sudo apt install ffmpeg`). Installer `ffmpeg` donne tous les formats et outils sur n'importe quel système. Transcribe n'a pas besoin de `ffmpeg` pour les formats courants.

</details>

<details>
<summary><b>Pourquoi mon Mac ou mon PC affiche-t-il un avertissement au premier lancement ?</b></summary>

flipfile n'est pas encore signé avec un Apple Developer ID ni un certificat de signature de code Windows payants, donc Gatekeeper et SmartScreen ne reconnaissent pas l'éditeur. Cela ne veut pas dire qu'un problème a été détecté. Voir [Premier lancement](#download) pour le clic unique, et [Vérifie ton téléchargement](#download) pour contrôler le fichier toi-même.

</details>

<details>
<summary><b>Quelles fonctions demandent un Mac ?</b></summary>

AI Summary demande un Mac avec Apple Intelligence (macOS 26, Apple Silicon), Remove BG demande macOS 14+, et l'écriture HEIC est réservée à macOS. WORD OCR fonctionne sur macOS et Windows. Tout le reste fonctionne aussi sous Windows, y compris Transcribe, AI Upscale et les niveaux de compression. Sous Linux, les documents, les photos, Transcribe et AI Upscale marchent directement ; la vidéo et l'audio demandent `ffmpeg`, et l'anneau ⌥ / Alt n'y est pas encore (utilise Resize / Quality dans le menu de notification).

</details>

<details>
<summary><b>Comment mettre à jour ?</b></summary>

flipfile cherche les mises à jour quelques secondes après son lancement ; s'il y en a une, clique sur **Update Now** dans la fenêtre. Tu peux aussi choisir **Check for Updates…** dans le menu de notification, ou lancer `brew upgrade --cask flipfile` / `winget upgrade wcksnrdn.flipfile`. Une copie installée depuis le Microsoft Store est tenue à jour par le Store.

</details>

<details>
<summary><b>Un fichier ne s'est pas converti. Que faire ?</b></summary>

La bulle à côté du cercle dit ce qui a échoué et pourquoi, fichier par fichier. Les solutions courantes sont dans [Troubleshooting](README.md#for-developers) (en anglais). Si ça ne règle pas le problème, [ouvre une issue](https://github.com/wcksnrdn/flipfile/issues) avec le type de fichier et ton système.

</details>

<br>

## Pour les développeurs

Comment lancer, compiler et tester flipfile, la structure du projet, son fonctionnement, les moteurs Office en détail et le dépannage se trouvent dans le [README en anglais](README.md#for-developers). Les rapports de bugs, les idées et les pull requests sont les bienvenus : lis d'abord [CONTRIBUTING.md](CONTRIBUTING.md).

<br>

## Remerciements

flipfile repose sur un excellent travail open source : [Tauri](https://tauri.app), [Typst](https://typst.app), [PDFium](https://pdfium.googlesource.com/pdfium/) (via [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries)), [whisper.cpp](https://github.com/ggml-org/whisper.cpp) et [Whisper](https://github.com/openai/whisper) d'OpenAI, [Silero VAD](https://github.com/snakers4/silero-vad), [Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN), [RestoreFormer++](https://github.com/wzhouxiff/RestoreFormerPlusPlus), [4xFaceUpSharpLDAT](https://github.com/Phhofm/models), [YuNet](https://github.com/opencv/opencv_zoo), [ONNX Runtime](https://onnxruntime.ai), [Symphonia](https://github.com/pdeljanov/Symphonia), [lopdf](https://github.com/J-F-Liu/lopdf), [oxipng](https://github.com/shssoichiro/oxipng), [rav1e](https://github.com/xiph/rav1e), [4xNomos8kSC](https://github.com/Phhofm/models/releases/tag/4xNomos8kSC), [FBCNN](https://github.com/jiaxi-jiang/FBCNN), [DDColor](https://github.com/piddnad/DDColor), [zip](https://github.com/zip-rs/zip2), [sevenz-rust2](https://github.com/hasenbanck/sevenz-rust2), [jxl-oxide](https://github.com/tirr-c/jxl-oxide) et [ttf-parser](https://github.com/harfbuzz/ttf-parser). Les licences des modèles sont listées dans [`src-tauri/models/LICENSES.md`](src-tauri/models/LICENSES.md).

<br>

<div align="center">

<img src="src-tauri/icons/128x128.png" width="64" alt="">

**flipfile** &nbsp;·&nbsp; Drop. Flip. Done.

[**Télécharger gratuitement**](https://github.com/wcksnrdn/flipfile/releases/latest) &nbsp;·&nbsp; [flipfile.satria.cloud](https://flipfile.satria.cloud)

<sub>[MIT](LICENSE) © wcksnrdn</sub>

<sub>Ce logiciel est basé en partie sur le travail de l'Independent JPEG Group.</sub>

</div>
