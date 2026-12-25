<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="120" alt="Icono de flipfile">

# flipfile

### Suelta un archivo. Apunta a un formato. Listo.

**El conversor de archivos que vive en tu escritorio como un único círculo de cristal.**<br>
Fotos, PDF, Word, Excel, PowerPoint, datos, vídeo, audio, escaneos y grabaciones,<br>
convertidos, comprimidos, ampliados y transcritos **en tu propio ordenador**.<br>
Sin subidas. Sin cuentas. Sin esperas.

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

<img src="docs/media/hero.webp" width="100%" alt="Introducción de flipfile: una tarjeta con una foto HEIC cae sobre el círculo de cristal y se voltea a JPG, y sigue volteándose cada vez más rápido, dejando una tarjeta en cada giro, hasta que las tarjetas de todos los formatos y herramientas forman un muro y el contador pasa de 150; una ola voltea el muro y el reverso de las tarjetas forma el logotipo y el nombre de flipfile, con No uploads, No account, Free & open source; luego las tarjetas se pliegan de nuevo en la primera">

<br>

[English](README.md) · [简体中文](README.zh-CN.md) · **Español** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Bahasa Indonesia](README.id.md) · [Bahasa Melayu](README.ms.md)

[**Descargar**](#download) &nbsp;·&nbsp; [Novedades](#whats-new) &nbsp;·&nbsp; [Funciones](#features) &nbsp;·&nbsp; [Cómo se usa](#how-to-use) &nbsp;·&nbsp; [Formatos](#supported-formats) &nbsp;·&nbsp; [Privacidad](#privacy--security) &nbsp;·&nbsp; [Preguntas frecuentes](#faq) &nbsp;·&nbsp; [Sitio web](https://flipfile.satria.cloud)

</div>

> [!NOTE]
> Esta es una traducción del [README en inglés](README.md) y puede ir por detrás de su última versión. Los nombres de botones, menús y porciones del anillo se escriben en inglés, tal como aparecen en la aplicación.

<br>

<a id="whats-new"></a>

## Novedades de la 0.16

> [!TIP]
> **PDF en los que se puede buscar.** Suelta un PDF escaneado, o una foto de un documento, en **Searchable** (Office → PDF Tools, macOS y Windows) y su texto se podrá buscar, seleccionar y copiar, con la página exactamente igual que antes.

- **Más herramientas PDF**: **Numbers** en cada página, una **Watermark** con tus propias palabras, y **Pages** para reordenar, girar o quitar páginas en una tarjeta junto al círculo. Los PDF combinados conservan sus formularios rellenables y sus marcadores. [Más ↓](#office-word-excel-powerpoint)
- **Liquid glass** *(macOS)*: el círculo ahora es de cristal transparente, y el Ring Workshop tiene cristal de verdad detrás.
- **Ring Look** *(macOS)*: temas de color en el Ring Workshop (Midnight, Ocean, Violet, Rose, Sunset, Forest, o tus propios colores), además de cuánto se esmerilan las porciones y lo oscuro que es el Workshop.
- **Show in Dock** *(macOS)*: desmárcalo en el menú de la barra de menús y flipfile se queda solo en la barra de menús. Pedido por [@beckermattan](https://github.com/beckermattan).

Todos los detalles en el [CHANGELOG](CHANGELOG.md) (en inglés).

<br>

## Por qué flipfile

<table>
<tr>
<td width="33%" valign="top">

### 🔒 Privado por diseño
Cada conversión se hace en tu ordenador. Los archivos nunca salen de él, no hay cuenta ni telemetría, y todo sigue funcionando con el Wi-Fi apagado.

</td>
<td width="33%" valign="top">

### ⚡ Al instante
Sin subidas, sin colas, sin "tu descarga empezará en 30 segundos". Arrastra al círculo, apunta a un formato, suelta. El resultado aparece junto al original.

</td>
<td width="33%" valign="top">

### 🧰 Lo hace todo
Más de 150 formatos y herramientas: HEIC del iPhone, PDF ⇄ Word, Excel y PowerPoint → PDF, formatos de datos, vídeo, audio, OCR, comprimir, ampliar, quitar el fondo, subtítulos y transcripciones.

</td>
</tr>
<tr>
<td width="33%" valign="top">

### ✦ IA en tu equipo
**Transcribe** (Whisper), **AI Upscale** (basado en Real-ESRGAN + restauración de caras) y **AI Summary** (Apple Intelligence) funcionan en local. Sin créditos, sin nube, sin marca de agua.

</td>
<td width="33%" valign="top">

### 🖨️ Office que parece Office
Word, Excel y PowerPoint se convierten en PDF que se parecen a los originales, **sin instalar nada**: flipfile tiene su propio motor de composición, y usa Office o LibreOffice si los tienes.

</td>
<td width="33%" valign="top">

### 💸 Gratis y de código abierto
Con licencia MIT, compilado públicamente por GitHub Actions, con sumas de verificación y procedencia de compilación firmada para cada instalador. Mac, Windows y Linux.

</td>
</tr>
</table>

<details>
<summary><b>flipfile frente a los conversores en línea</b></summary>

| | **flipfile** | Conversores en línea típicos |
|---|---|---|
| Adónde van tus archivos | A ninguna parte: se convierten en tu ordenador | Se suben al servidor de otra persona |
| Cuenta, registro | Ninguno | A menudo obligatorio para archivos grandes |
| Minutos gratis, límite de tamaño, límites diarios | Ninguno | Habituales |
| Colas y esperas | Ninguna | Habituales en los planes gratuitos |
| Marcas de agua y anuncios | Ninguno | Habituales |
| Funciona sin conexión | Sí | No |
| Precio | Gratis (MIT) | Plan gratuito y luego suscripción |

</details>

<br>

## Míralo en acción

<table>
<tr>
<td width="50%" valign="top">

**Arrastra, apunta, suelta**<br>
<sub>Muévete hacia un formato, su porción se ilumina, suelta. El resultado aparece junto al original.</sub>

<img src="docs/media/drag.webp" width="100%" alt="Arrastrar una foto HEIC a flipfile y soltarla sobre JPG">

</td>
<td width="50%" valign="top">

**Comprimir, viendo el tamaño antes**<br>
<sub>Mantén pulsado ⌥ Option / Alt mientras arrastras: elige un nivel y mira el tamaño que tendrá antes de soltar.</sub>

<img src="docs/media/compress.webp" width="100%" alt="Al mantener Option aparece el anillo de compresión; la foto queda un 85% más pequeña">

</td>
</tr>
<tr>
<td width="50%" valign="top">

**Un lote entero de una vez**<br>
<sub>Selecciona diez fotos, suéltalas juntas y míralas terminar una a una.</sub>

<img src="docs/media/batch.webp" width="100%" alt="Diez fotos convertidas a WEBP a la vez, cada una con una marca de verificación">

</td>
<td width="50%" valign="top">

**PDF → Word que puedes editar**<br>
<sub>Tablas, columnas, encabezados e imágenes se reconstruyen, no se pegan como imágenes.</sub>

<img src="docs/media/pdf.webp" width="100%" alt="Un PDF convertido a Word y abierto, con su tabla y sus dos columnas resaltadas">

</td>
</tr>
<tr>
<td width="50%" valign="top">

**Escaneos y fotos → texto**<br>
<sub>WORD OCR lee tiques y páginas escaneadas con el reconocimiento de texto de tu propio ordenador.</sub>

<img src="docs/media/ocr.webp" width="100%" alt="La foto de un tique convertida en un documento de Word editable">

</td>
<td width="50%" valign="top">

**Funciona sin conexión**<br>
<sub>Apaga el Wi-Fi: todo se sigue convirtiendo, porque nunca se sube nada.</sub>

<img src="docs/media/offline.webp" width="100%" alt="Apagar el Wi-Fi desde la barra de menús">

</td>
</tr>
</table>

<br>

<a id="features"></a>

## Funciones

| | Función | Qué hace | Funciona en |
|---|---|---|---|
| 🗜️ | [**Niveles de compresión**](#compress-levels) | Fotos, PDF, Word/Excel/PowerPoint, OpenDocument, EPUB, GIF, vídeos y grabaciones, cuatro niveles, tamaño visible antes de soltar | macOS · Windows *(Linux: ajustes en la bandeja)* |
| 🎙️ | [**Transcribe**](#transcribe) | Grabaciones y vídeos → subtítulos SRT/VTT/ASS, letras sincronizadas LRC o transcripciones TXT, Word, Markdown, 99 idiomas; archivos de subtítulos convertidos entre formatos | macOS · Windows · Linux |
| 🗂️ | [**Archivos comprimidos**](#archives) | Archivos y carpetas → ZIP, 7Z, TAR.GZ, TAR.XZ, TAR.ZST, TAR.BZ2; extraer ZIP, 7Z, RAR, TAR, GZ, ISO y más; convertir un formato de archivo comprimido en otro | macOS · Windows · Linux |
| 🔤 | [**Fuentes**](#fonts) | TTF/OTF ⇄ WOFF ⇄ WOFF2, se conservan todas las tablas | macOS · Windows · Linux |
| 🔍 | [**AI Upscale**](#ai-upscale) | Fotos a 2× o 4× con textura real y caras en HD, con sus propios colores; documentos y capturas con el texto reescrito nítido; fotos en blanco y negro coloreadas | macOS · Windows · Linux |
| ✦ | [**AI Summary**](#ai-summary) | Cualquier documento o grabación explicado: titular, puntos clave, cifras, tareas; hazle preguntas | macOS 26 con Apple Intelligence |
| 📄 | [**Office**](#office-word-excel-powerpoint) | Word ⇄ PDF, Excel → PDF, PowerPoint ⇄ PDF/Word/imágenes, cualquier cosa → diapositivas | macOS · Windows · Linux |
| 🔤 | [**WORD OCR**](#office-word-excel-powerpoint) | Escaneos y fotos de documentos → Word editable | macOS · Windows |
| 🎨 | [**Photo Editor**](#photo-editor) | Ajustar, estilos, recortar, girar, voltear y redimensionar una foto junto al círculo, guardada a resolución completa | macOS · Windows · Linux |
| 🖼️ | [**Fotos**](#photos) | 20 formatos de imagen, incluidos HEIC, AVIF, JPEG XL, EXR, RAW; quitar el fondo, transformar, cuadrado, GIF, ICO/ICNS | macOS · Windows · Linux |
| 🎬 | [**Vídeo y audio**](#video--audio) | MP4, MOV, WEBM, MKV, AVI, FLV, clips GIF; silenciar, extraer audio, 1080p/720p; 11 formatos de audio | macOS · Windows · Linux *(algunos necesitan `ffmpeg`)* |
| 🧩 | [**Ring Workshop**](#make-it-yours) | Reorganiza los anillos, crea los tuyos, cambia de perfil de trabajo | macOS · Windows · Linux |

<a id="compress-levels"></a>

### Niveles de compresión

Mantén pulsado <kbd>⌥ Option</kbd> (macOS) o <kbd>Alt</kbd> (Windows) mientras arrastras. El anillo muestra cuatro niveles de compresión, **Light · Balanced · Strong · Extreme**, junto a los tamaños predefinidos **50% · 1080p · 720p · Original**. Apunta a un nivel y el círculo te dice qué hará con tus archivos **antes de soltar**, por ejemplo `4.2 MB → 610 KB` y `−85% · Fine detail softens · max 1920 px`; la porción de cada nivel muestra también su tamaño estimado. Los niveles también se pueden poner en cualquier anillo desde el **Ring Workshop** (categoría *Compress*), donde muestran su tamaño igual, sin pulsar ninguna tecla.

| Nivel | Fotos | PDF *(imágenes que contienen; el texto sigue nítido y seleccionable)* | Word, Excel, PowerPoint, OpenDocument *(imágenes que contienen, al tamaño en que se ven)* | EPUB | GIF animados | Vídeos (MP4) | Grabaciones (M4A) |
|---|---|---|---|---|---|---|---|
| **Light** | Se ve igual | Imágenes a 200 ppp | Imágenes a 200 ppp | Imágenes de hasta 2400 px | Todos los fotogramas, colores exactos | Se ve igual, hasta 1080p | 160 kbps |
| **Balanced** | Cuesta notar la diferencia | Imágenes a 150 ppp | Imágenes a 150 ppp | Imágenes de hasta 1800 px | Menos colores | Algo más suave, hasta 1080p | 128 kbps |
| **Strong** | Los detalles finos se suavizan, máx. 1920 px | Imágenes a 110 ppp | Imágenes a 110 ppp | Imágenes de hasta 1400 px | Máx. 480 px | Más suave, 720p | 96 kbps |
| **Extreme** | Visiblemente suave, máx. 1280 px | Imágenes a 72 ppp | Imágenes a 72 ppp | Imágenes de hasta 1000 px | La mitad de fotogramas, máx. 320 px | Con bloques en movimiento, 480p | 48 kbps mono |

- **Los documentos siguen siendo documentos**: un `.docx` vuelve como `.docx`, con su texto, estilos, fórmulas, gráficos, macros y diseño intactos. Como la función *Compress Pictures* de Word, cada imagen se escala a la resolución del nivel según el tamaño con que se muestra en el documento (recortes incluidos), las fotos pegadas como PNG pasan a JPEG a partir de Balanced (las capturas y las imágenes con transparencia siguen en PNG), y los vídeos y grabaciones de las presentaciones reciben la tasa de bits del nivel. Funciona con DOCX, XLSX, PPTX (y sus variantes con macros y plantillas), ODT, ODS, ODP, ODG y EPUB. Los documentos firmados no se tocan, porque cualquier cambio rompería la firma; los antiguos `.doc`, `.xls` y `.ppt` hay que guardarlos antes en el formato nuevo.
- **Los GIF siguen animados**: cada fotograma guarda solo lo que cambia, con una paleta compartida cuando ocupa menos.
- **Camera RAW, PSD y JPEG 2000** pasan a JPG en todos los niveles, en macOS y Windows (`CR2 → JPG`).
- **Medido, no adivinado**: las fotos, los PDF, los documentos y los GIF se comprimen en memoria para conocer su tamaño; el de vídeos y grabaciones (también los que van dentro de presentaciones) se calcula a partir de su duración (`≈`, con un margen de un 5% para vídeos en un Mac).
- **Nunca más grande que el original**: un archivo que no puede reducirse se copia y se marca como "Already compact". Los resultados se guardan junto al original como `name_compressed.ext`.
- **Tu formato cuando conviene**: JPG, WebP, AVIF y HEIC se quedan en su formato; PNG y TIFF siguen sin pérdida en Light y pasan a JPG (WebP si tienen transparencia) a partir de Balanced, y flipfile lo indica (`PNG → JPG`).
- **Integrado en macOS y Windows**: los vídeos y grabaciones se recodifican con `ffmpeg` si está instalado; si no, con AVFoundation en macOS (codificador por hardware, un vídeo 1080p de 47 s en 2–8 s) o Media Foundation en Windows; en Linux necesitan `ffmpeg`. Los vídeos en vertical siguen en vertical.
- **Una burbuja lo resume** tras soltar: tamaños, el ahorro, las **ventajas** (espacio ahorrado, límites de subida y de adjuntos que ahora cumple) y los **costes**, con un botón para mostrar el resultado.

> En Windows, mantener Alt mientras arrastras desde el Explorador de archivos suele significar "crear acceso directo"; flipfile siempre lee los archivos arrastrados y nunca mueve, enlaza ni modifica los originales. Linux no tiene anillo de Option/Alt (Wayland no deja que una aplicación lea una tecla pulsada mientras otra tiene el foco): añade los niveles a un anillo en el Ring Workshop.

<a id="transcribe"></a>

### Transcribe

Suelta una clase, una reunión, una nota de voz de WhatsApp o un vídeo en **Music → Transcribe** (o **Video → Tools → Subtitles**) y flipfile escribe lo que se dice, en el idioma en que se dijo.

- **Subtítulos**: **SRT**, **VTT** o **ASS**, con el nombre del vídeo (`lecture.mp4` → `lecture.srt`) para que los reproductores los carguen solos. Un subtítulo por frase, las largas cortadas tras una coma, nunca más de dos líneas ni siete segundos.
- **Letras sincronizadas**: **LRC** para reproductores de música, una línea por frase (`song.mp3` → `song.lrc`).
- **También archivos de subtítulos**: suelta un `.srt`, `.vtt`, `.ass`, `.ssa`, `.lrc` o `.sbv` de YouTube en el mismo anillo y se convierte en lugar de transcribirse, conservando saltos de línea y cursivas. Se leen UTF-8, UTF-16 y codificaciones antiguas de Windows.
- **Transcripciones**: **TXT**, **Word** o **Markdown**, en párrafos cortos con una marca de tiempo que cae a un tercio de segundo, como mucho, de la primera palabra de cada párrafo (`meeting_transcript.docx`).
- **Solo la voz**: primero se eliminan silencios, música y ruido (Silero VAD), así que un minuto en silencio o una canción nunca se convierten en frases inventadas.
- **Cualquier grabación**: MP3, M4A, WAV, FLAC, OGG y notas de voz Opus, AIFF, CAF, y el sonido de MP4, MOV, MKV y WebM, leídos por el propio flipfile; otros formatos a través del sistema o de `ffmpeg`. Hasta 5 horas.
- **99 idiomas**, detectados solos (indonesio, inglés, javanés, malayo, japonés, …). Escribe lo que oye, así que nombres y jerga pueden salir escritos de oído.
- **Y luego lo esencial**: en un Mac con Apple Intelligence, suelta la grabación en **AI ✦** para transcribirla y resumirla de una vez.
- **Privado y rápido**: el modelo `small` de [Whisper](https://github.com/openai/whisper) de OpenAI (unos 190 MB, incluido en flipfile) funciona mediante [whisper.cpp](https://github.com/ggml-org/whisper.cpp): en la GPU en Apple silicon, en el procesador en los demás. El círculo muestra por dónde va.

<sub>macOS 13 Ventura o posterior, Windows 10 o posterior, Linux (los procesadores x86-64 necesitan AVX2, de 2013 en adelante).</sub>

<a id="ai-upscale"></a>

### AI Upscale

Suelta una imagen en **Upscale** (*Photo → Tools*) y elige qué es. Las fotos y la escritura necesitan cosas opuestas: una foto quiere que se dibuje detalle, la escritura no quiere ninguna letra inventada. Por eso hay tres:

- **Photo 2× · 4×**: una foto más grande *y* mejor, con sus propios colores.
  - **Sus colores, un poco más frescos**: los colores siguen siendo los de la foto; los apagados ganan algo de vida y la imagen un poco de claridad, nunca otro tono.
  - **Nítida y natural de cerca**: [Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN) x4plus combinado con [4xNomos8kSC](https://github.com/Phhofm/models/releases/tag/4xNomos8kSC) (x4plus entrenado además con fotos reales): hojas, telas y piel siguen nítidas y siguen pareciendo una foto al hacer zoom, se limpia la compresión JPEG y se enfocan las fotos algo borrosas.
  - **Caras en HD**: se localiza cada cara (Vision en el Mac, [YuNet](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet) en los demás) y la dibuja [4xFaceUpSharpLDAT](https://github.com/Phhofm/models/releases/tag/4xFaceUpDAT_Series): ojos, pestañas, cejas, pelo y piel nítidos, mientras gafas, joyas y rasgos se quedan como están. Las caras pequeñas o dañadas las restaura antes [RestoreFormer++](https://github.com/wzhouxiff/RestoreFormerPlusPlus).
- **Text 2× · 4×**: documentos, capturas de pantalla, chats y carteles. Se lee la escritura (Vision en el Mac, el OCR propio de Windows) y cada palabra leída con seguridad **se vuelve a escribir**, nítida, con la fuente, el tamaño, el grosor y el color de tinta más parecidos, sobre el fondo de la propia imagen (una fila azul de una tabla sigue azul). Antes se limpia el moteado JPEG ([FBCNN](https://github.com/jiaxi-jiang/FBCNN)); formas y líneas se amplían fielmente. Una palabra solo se reescribe si dos lecturas coinciden y es una palabra real (o un número, una fecha, una dirección); las palabras dudosas, las letras decorativas y el texto muy pequeño conservan sus propios píxeles, enfocados. Nunca se inventa ninguna palabra.
- **Plain 2× · 4×**: solo más grande, con textura y caras, los colores exactamente como son.

Para colorear una foto en blanco y negro o sepia, suéltala en **Colorize** (*Photo → Tools*): [DDColor](https://github.com/piddnad/DDColor) añade los colores y la foto conserva su propia luz, sombra y detalle. Una foto que ya tiene color no se toca.

El mismo formato que el original (`photo_2x.jpg` sigue siendo JPG, `logo_4x.png` conserva su transparencia), resultados de hasta **200 MP**. Funciona con tu hardware: el Neural Engine y la GPU en un Mac, cualquier GPU DirectX 12 en Windows (DirectML), el procesador en Linux.

Upscale Photo dibuja detalle verosímil en lugar de recuperar lo que la cámara nunca captó; Upscale Text reescribe palabras, así que la fuente es la fuente libre o del sistema más parecida, no siempre la original.

<sub>Upscale Text reescribe palabras en macOS y Windows; en Linux (aún sin OCR del sistema) amplía la escritura fielmente y la limpia.</sub>

<a id="ai-summary"></a>

### AI Summary

¿No tienes tiempo de leer un informe de 40 páginas? Suéltalo en **AI ✦** en el vestíbulo. Se abre un panel de cristal junto al círculo y **Apple Intelligence** te lo explica en directo: qué tipo de documento es, un titular, lo único que hay que saber, puntos clave, cifras clave (importes, fechas, plazos), tareas con quién y cuándo, y sus temas.

- **Cualquier documento**: PDF, Word, PowerPoint, Excel, Markdown, páginas web, libros electrónicos, escaneos y fotos de texto, y grabaciones y vídeos (transcritos antes).
- **También los largos**: se leen por partes, mostrando sus notas sobre la marcha; un libro se reduce primero a sus pasajes más reveladores.
- **Pregúntale lo que quieras**: escribe una pregunta o toca una sugerida, y obtén una respuesta sacada del propio documento (o un sencillo "el documento no lo dice").
- **Tu idioma**: escrito en el idioma del documento; con un clic se traduce al idioma de tu Mac y vuelta.
- **Guárdalo**: copia (`⌘C`) o guarda junto al original como `name_summary.md` (`⌘S`).

<sub>Necesita un Mac con Apple silicon, macOS 26 o posterior y Apple Intelligence activado. En los demás sistemas la porción simplemente no aparece.</sub>

<a id="office-word-excel-powerpoint"></a>

### Office: Word, Excel, PowerPoint

<img align="right" src="docs/media/excel-to-pdf.webp" width="44%" alt="Una cuenta de resultados impresa desde Excel por flipfile, con formatos contables en rupias y un total con doble subrayado">

- **Word → PDF** con la paginación de Word, **PDF → Word** que puedes editar (tablas reales, columnas, encabezados y pies de página, números de página automáticos).
- **Excel → PDF** tal como lo imprime Excel: configuración de página, filas de título repetidas, celdas combinadas, logotipos y **números exactamente como los muestra Excel**, incluidos los formatos contables y de rupias, con los separadores de tu región.
- **PowerPoint → PDF / imágenes / documento de Word** con notas del orador, y **cualquier cosa → PowerPoint**: PDF, fotos, documentos y tablas se convierten en diapositivas.
- **Combinar PDF**: suelta varios PDF (y fotos, si quieres) en **PDF** y se convierten en un único PDF, en el orden en que los soltaste. Las páginas se copian tal cual, así que el texto sigue siendo texto; las fotos reciben páginas del tamaño de los documentos que las rodean.
- **WORD OCR**: los escaneos y fotos de documentos se convierten en Word editable, leídos por el reconocimiento de texto de tu ordenador, con el escaneo detrás del texto para que sellos y firmas se mantengan.
- **Documentos y datos**: Markdown, TXT, HTML, RTF, EPUB, ODT; Excel, CSV, TSV, JSON, YAML, XML, SQL y tablas Markdown, en cualquier dirección.
- **Herramientas PDF** (Office → PDF): **Split** cada página en su propio PDF, **Rotate** todas las páginas un cuarto de vuelta (nada más cambia en el archivo), saca las **Images** que contiene (las fotos salen como el JPEG exacto guardado en el PDF, un logotipo repetido en cada página, una sola vez) y **Unlock** un PDF que se abre libremente pero prohíbe imprimir o copiar. Los PDF que piden contraseña para abrirse siguen bloqueados. Varios PDF soltados en **PDF** se combinan, con sus formularios rellenables y sus marcadores.
- **Searchable** (Office → PDF): un PDF escaneado, o la foto de un documento, se convierte en un PDF cuyo texto se puede buscar, seleccionar y copiar. Cada palabra la reconoce tu propio ordenador y se escribe de forma invisible sobre el escaneo, así que la página se ve exactamente igual *(macOS y Windows)*.
- **Numbers** y **Watermark** (Office → PDF): cada página numerada abajo, o tus propias palabras ("CONFIDENTIAL", "DRAFT") cruzando cada página, ligeras y translúcidas. Ambas quedan derechas en las páginas giradas.
- **Pages** (Office → PDF): las páginas de un PDF se abren en una tarjeta junto al círculo; arrástralas a otro orden, gíralas o quita algunas, y guarda un PDF nuevo junto al original. Cada página se conserva tal cual, con su texto, enlaces y campos de formulario.

Microsoft Office o LibreOffice se usan si están instalados; si no, lo hace el propio motor de flipfile (construido sobre [Typst](https://typst.app) y PDFium). **No hay que instalar nada en ningún caso.** [Detalles del motor (en inglés) ↓](README.md#office-in-detail)

<br clear="right">

<a id="photos"></a>

### Fotos

- **20 formatos**, de lectura y escritura: JPG, PNG, WebP, HEIC, AVIF, JPEG XL, TIFF, BMP, GIF, ICO, ICNS, TGA, EXR, HDR, QOI, PPM, SVG; lectura de PSD, JPEG 2000 y camera RAW.
- **Remove BG** *(macOS 14+)*: el sujeto recortado en un PNG transparente por macOS Vision, sin conexión.
- **Comprimir a un tamaño** (1 MB · 500 KB · 200 KB · 100 KB) o **sin pérdida**, **transformar** (girar, voltear, escala de grises), **Square 1:1** (fondo blanco en JPG/BMP, transparente en los demás), **GIF animado** a partir de varias fotos, **Slides** con fotos, **Clean EXIF** (se eliminan los datos GPS y de la cámara, sin pérdida en JPG y PNG).
- **Las animaciones siguen animadas**: un GIF, WebP o PNG animado convertido a GIF, WEBP o PNG conserva cada fotograma y su ritmo (un GIF animado en WebP suele ocupar una fracción; el PNG pasa a APNG).
- **Los colores no cambian**: las fotos en Display P3 (iPhone, capturas de Mac) se convierten a sRGB para que se vean igual en todas partes.

<a id="photo-editor"></a>

### Photo Editor

Suelta una foto en **Edit** (anillo *Photo*) y se abre en una tarjeta junto al círculo.

- **Adjust**: brillo, contraste, saturación y calidez, cada uno en una pista que muestra su efecto. Haz doble clic en un control deslizante para restablecerlo.
- **Looks**: Vivid, Bright, Warm, Cool, Dramatic, Fade, Mono y Noir, cada uno con vista previa en tu foto. Un look mueve los controles, así que puedes afinarlo.
- **Crop & Rotate**: arrastra las esquinas o fija una proporción (Square, 4:5, 3:4, 2:3, 9:16, 4:3, 3:2, 16:9, la original); gira y voltea, y el recorte te sigue.
- **Resize**: un ancho o alto exacto, 75 / 50 / 25 %, o el lado más largo (3840 · 2560 · 1920 · 1280 · 1080 px). La foto se encoge en pantalla para mostrar su nuevo tamaño, y nunca se agranda.
- **Undo / redo** (<kbd>⌘ Z</kbd> / <kbd>⇧ ⌘ Z</kbd>; en Windows y Linux <kbd>Ctrl Z</kbd> / <kbd>Ctrl Y</kbd>), mantén <kbd>\\</kbd> o **Hold to compare** para verla sin los ajustes, **Cancel** pregunta antes de descartar los cambios.
- **Save** escribe `photo_edited.jpg` junto al original, a resolución completa y en su propio formato (HEIC, PNG con transparencia, WebP...; camera RAW y PSD pasan a JPG); el círculo dice **Saved**, haz clic para mostrar el archivo. <kbd>⌘ S</kbd> / <kbd>Ctrl S</kbd> guarda y sigues editando.
- **S · M · L** y el tirador de la esquina cambian el tamaño del editor, y el tamaño se recuerda.

La vista previa se calcula con la misma aritmética que la foto guardada, así que lo que ves es lo que obtienes.

<a id="video--audio"></a>

### Vídeo y audio

- **Vídeo**: MP4, MOV, WEBM, MKV, AVI, FLV y **clips GIF**; **Mute**, **extraer audio**, **1080p / 720p**, **Compress**, **Subtitles**.
- **Audio**: MP3, WAV, M4A (AAC), FLAC, OGG, AIFF, OPUS, AAC, CAF, ALAC, WMA; suelta un vídeo en cualquier formato de audio para sacar su banda sonora.
- **Integrado donde el sistema lo permite**: se usa `ffmpeg` si está (todos los formatos y herramientas). Sin él, macOS convierte WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF, MP4 y MOV y hace Mute, 1080p, 720p y Compress por sí solo; Windows hace MP4, Mute, 1080p, 720p y Compress. El resto de conversiones de audio en Windows, y el vídeo y el audio en Linux, necesitan `ffmpeg`.

<a id="archives"></a>

### Archivos comprimidos

Suelta archivos o carpetas enteras en **Files** en el vestíbulo.

- **Empaquetar**: **ZIP**, **7Z**, **TAR.GZ**, y en **More** TAR, TAR.XZ, TAR.ZST y TAR.BZ2. Todo lo que sueltas va a un único archivo junto a ello: `Photos.zip` para una carpeta, `report.zip` para un archivo, `Archive.zip` para varios. Las carpetas conservan su estructura, fechas de modificación, permisos y enlaces; `.DS_Store` y `Thumbs.db` se omiten. ZIP comprime cada archivo en su propio núcleo y guarda tal cual las fotos, vídeos y otros archivos ya comprimidos; 7Z usa LZMA2 en todos los núcleos.
- **Extraer**: ZIP (incluidos Deflate64, BZip2, LZMA, XZ, Zstandard), 7Z, TAR, TAR.GZ, TAR.XZ, TAR.ZST, TAR.BZ2, TAR.LZ y archivos sueltos `.gz`, `.xz`, `.zst`, `.bz2`, leídos por el propio flipfile. RAR, ISO, CAB, XAR, CPIO y DEB se abren con el compresor que ya trae el sistema (macOS, y Windows 11 para RAR). Un archivo que contiene un solo archivo o carpeta te da ese archivo o carpeta; si no, una carpeta con el nombre del archivo comprimido.
- **Convertir**: suelta un archivo comprimido en otro formato y se convierte con el mismo contenido (`photos.rar` → `photos.zip`).
- **Contraseñas**: **ZIP · password** (en el anillo Files) y **7Z · password** (en More) cifran lo que sueltas con AES-256; 7Z oculta también los nombres de archivo. flipfile pide la contraseña dos veces y nunca la guarda. Un archivo comprimido soltado ahí recibe una copia cifrada (`photos_locked.zip`). **Extract** pide la contraseña de un ZIP o 7Z cifrado, y vuelve a pedirla si era incorrecta. Quien lo reciba puede abrir los ZIP AES con flipfile, 7-Zip, WinRAR o Keka; los descompresores integrados de macOS y de Windows antiguos solo leen el viejo esquema ZipCrypto.
- **Seguro con cualquier descarga**: nada se escribe fuera de la carpeta de destino (sin "zip slip"), se descartan los enlaces que apuntan fuera, se detiene un archivo que llenaría el disco y, si algo falla, no queda nada a medio extraer. Los archivos con contraseña se indican como tales.

<a id="fonts"></a>

### Fuentes

**Files → Fonts** convierte una fuente de escritorio en una fuente web y al revés: **WOFF2** (la más pequeña, para sitios web), **WOFF** o **TTF/OTF** para instalar. Los contornos TrueType se reescriben como WOFF2 está pensado (la misma transformación que usa el codificador de Google), así que un TTF de 400 KB suele quedarse en unos 140 KB. Todas las tablas vuelven sin cambios, así que se conservan el hinting, el kerning, los ejes variables y los glifos en color. El formato de escritorio depende de los contornos de la fuente: TrueType da `.ttf`, PostScript (CFF) da `.otf`. Las colecciones de fuentes (`.ttc`) no se convierten.

<a id="make-it-yours"></a>

### Hazlo tuyo

- **Ring Workshop** (<kbd>⌘ ,</kbd> / <kbd>Ctrl ,</kbd>): reordena todos los anillos o cambia a un **Direct Ring** de 3–10 huecos que se abre al momento. Perfiles incluidos (*Designer & Web*, *Developer & Data*, *Office & Docs*, *Creator & Media*) y los tuyos.
- **Pega** una imagen o archivos copiados con <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd>; **muestra u oculta** flipfile desde cualquier sitio con <kbd>⌘ ⇧ K</kbd> / <kbd>Ctrl ⇧ K</kbd>.
- **Barra de menús / bandeja**: **Keep on Top** (el círculo se queda por encima de las demás ventanas), **Show in Dock** (macOS), conversiones recientes, **Undo** (los resultados van a la Papelera, así que se pueden recuperar), tamaño y calidad predeterminados.
- **Actualizaciones con un clic**, firmadas y verificadas, desde la propia aplicación.
- **Cristal nativo**: Liquid Glass transparente en macOS 26, con temas de color en el Ring Workshop; en Windows y Linux un círculo casi opaco, para que sus etiquetas se lean bien sobre cualquier ventana.

<br>

<a id="download"></a>

## Descargar

Consigue la última versión en **[Releases](https://github.com/wcksnrdn/flipfile/releases/latest)** (unos 600 MB, en Linux hasta 700 MB: los modelos de IA para ampliar, colorear y transcribir son la mayor parte).

| Tu ordenador | Instalación |
|---|---|
| **macOS** (Apple silicon e Intel) | `brew install wcksnrdn/tap/flipfile` |
| **Windows** 10 / 11 | `winget install wcksnrdn.flipfile` · o `flipfile_x.y.z_x64-setup.exe` |
| Mac con Apple silicon (M1–M4) | `flipfile_x.y.z_aarch64.dmg` |
| Mac con Intel | `flipfile_x.y.z_x64.dmg` |
| **Linux** | Debian/Ubuntu `.deb` · Fedora `.rpm` · cualquier distribución `.AppImage` |

O en una sola línea:

```bash
# macOS & Linux
curl -fsSL https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.sh | sh
```

```powershell
# Windows 10 / 11 (PowerShell)
irm https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.ps1 | iex
```

<details>
<summary><b>Primer arranque: "can't be verified" o "Windows protected your PC"</b></summary>

flipfile aún no está notarizado por Apple ni firmado para Windows (eso requiere certificados de pago), así que el primer arranque necesita un clic más:

- **macOS**: abre flipfile, haz clic en **Done**, ve a **System Settings → Privacy & Security** y haz clic en **Open Anyway**. Solo una vez.
- **Windows**: haz clic en **More info → Run anyway**.
- **Linux**: `sudo apt install ./flipfile_*.deb`, `sudo dnf install ./flipfile-*.rpm`, o `chmod +x` al AppImage y ejecútalo.

</details>

<details>
<summary><b>Verifica tu descarga</b></summary>

El aviso anterior significa que aún no hay certificado de pago, no que se haya detectado nada. Puedes comprobar el archivo tú mismo:

- **Procedencia de la compilación**: cada instalador lo compila GitHub Actions a partir del commit etiquetado y lleva una atestación firmada. `gh attestation verify flipfile_x.y.z_aarch64.dmg --repo wcksnrdn/flipfile` muestra el flujo de trabajo y el commit que lo generaron, y falla si el archivo se ha modificado.
- **Sumas de verificación**: compáralas con `SHA256SUMS.txt` de la página de la versión usando `shasum -a 256 -c SHA256SUMS.txt --ignore-missing` (Windows: `certutil -hashfile <file> SHA256`).
- **Prueba sin conexión**: apaga el Wi-Fi; todas las funciones siguen funcionando.

Detalles en [SECURITY.md](SECURITY.md#verify-your-download) (en inglés).

</details>

<br>

<a id="how-to-use"></a>

## Cómo se usa

1. **Arrastra** archivos al círculo de cristal. A su alrededor se abre el **vestíbulo**: **Photo · Office · Video · Music · Files** (y **AI ✦** en los Mac con Apple Intelligence).
2. **Apunta** hacia una sala para entrar y luego hacia un formato o herramienta. Cada porción **Back ‹** está justo por donde entraste, así que volver es un movimiento mínimo.
3. **Suelta.** El resultado aparece junto al original. Haz clic en el círculo para mostrarlo.

Mantén pulsado <kbd>⌥ Option</kbd> / <kbd>Alt</kbd> mientras arrastras para ver en su lugar los **niveles de compresión** y los tamaños predefinidos.

<details>
<summary><b>Cada anillo, porción a porción</b></summary>

| Anillo | Porciones |
|---|---|
| **Vestíbulo** | **Photo** · **Office** · **Video** · **Music** · **Files** · **AI ✦** *(resumen, macOS)* |
| **Photo** | JPG · PNG · WEBP · HEIC · PDF · **Edit** *(Photo Editor)* · **Formats •••** · **Tools ✦** · Back ‹ |
| **Photo → Formats** | AVIF · TIFF · GIF · BMP · ICO *(multi)* · ICNS *(macOS)* · **Pro / 3D •••** · Back ‹ |
| **Photo → Formats → Pro / 3D** | JPEG · TGA *(juegos)* · EXR *(32f HDR)* · HDR *(RGBE)* · QOI *(rápido)* · JXL *(sin pérdida)* · PPM *(netpbm)* · SVG *(incrustado)* · Back ‹ |
| **Photo → Tools** | **Compress** *(tamaño objetivo)* · **Remove BG** *(macOS)* · **Upscale** *(Photo · Text · Plain, 2× / 4×)* · **Colorize** *(B/N)* · **Transform** · **Square 1:1** · **GIF anim** · **Slides** *(pptx)* · **Clean EXIF** · Back ‹ |
| **Photo → Tools → Compress** | Auto · 1 MB max · 500 KB max · 200 KB max · 100 KB max · Lossless · Back ‹ |
| **Photo → Tools → Transform** | Rotate 90° › · Rotate ‹ 90° · Rotate 180° · Flip horiz · Flip vert · B&W gray · Back ‹ |
| **Office** | PDF · WORD *(docx)* · **WORD OCR** · EXCEL *(xlsx)* · **SLIDES** *(pptx)* · CSV · **Docs •••** · **Data •••** · **PDF Tools ✦** · Back ‹ |
| **Office → Docs** | MD · TXT · HTML · RTF · EPUB · ODT · Back ‹ |
| **Office → Data** | JSON · TSV · YAML · XML · SQL *(insert)* · MD *(tabla)* · Back ‹ |
| **Office → PDF Tools** | Split *(páginas)* · Rotate *(90° ›)* · Images *(extraer)* · Unlock *(sin límites)* · Searchable *(OCR)* · Numbers · Watermark · Pages *(ordenar)* · Back ‹ |
| **Video** | MP4 · MOV · WEBM · MKV · AVI · **GIF** *(clip)* · **Tools ✦** · Back ‹ |
| **Video → Tools** | **Compress** · **Mute** · **Audio** *(extraer)* · **1080p** · **720p** · FLV · **Subtitles ✦** · Back ‹ |
| **Music** | MP3 · WAV · M4A *(AAC)* · FLAC · OGG · **More •••** · **Transcribe ✦** · Back ‹ |
| **Music → More** | AIFF · OPUS · AAC · CAF · ALAC *(sin pérdida)* · WMA · Back ‹ |
| **Transcribe** / **Subtitles** | SRT *(subtítulos)* · VTT *(subtítulos web)* · LRC *(letras)* · ASS *(con estilo)* · TXT *(transcripción)* · WORD *(transcripción)* · MD *(notas)* · Back ‹ |
| **Files** | ZIP · 7Z *(el más pequeño)* · TAR.GZ · **Extract** *(descomprimir)* · ZIP *(contraseña)* · **More •••** · **Fonts** · Back ‹ |
| **Files → More** | TAR *(simple)* · TAR.XZ *(pequeño)* · TAR.ZST *(rápido)* · TAR.BZ2 · 7Z *(contraseña)* · Back ‹ |
| **Files → Fonts** | TTF/OTF *(escritorio)* · WOFF *(web)* · WOFF2 *(web, pequeño)* · Back ‹ |
| **Anillo ⌥ / Alt** | **Light** · **Balanced** · **Strong** · **Extreme** · 50% · 1080p · 720p · Original |

El anillo solo cambia cuando *entras* en una porción, así que nunca salta de un lado a otro mientras te quedas quieto.

</details>

<details>
<summary><b>Atajos de teclado</b></summary>

| Atajo | Acción |
|---|---|
| <kbd>⌘ ⇧ K</kbd> / <kbd>Ctrl ⇧ K</kbd> | Mostrar / ocultar flipfile desde cualquier sitio |
| <kbd>⌘ ,</kbd> / <kbd>Ctrl ,</kbd> | Abrir / cerrar el Ring Workshop |
| <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd> | Pegar una imagen o archivos copiados |
| <kbd>⌥ Option</kbd> / <kbd>Alt</kbd> *(mantener al arrastrar)* | Niveles de compresión (con su tamaño) y tamaños predefinidos |
| <kbd>Esc</kbd> | Cancelar un pegado, cerrar el Ring Workshop o cancelar el Photo Editor |
| <kbd>⌘ Q</kbd> / <kbd>Ctrl Q</kbd> | Salir |

</details>

<details>
<summary><b>Pegar, resultados, la bandeja y tamaños predeterminados</b></summary>

**Pegar**: haz clic en el círculo, pulsa <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd>, apunta a un formato y **haz clic**. Una imagen copiada se guarda en **Downloads** como `Clipboard 2026-10-20 at 14.03.12.png`; los archivos copiados se convierten junto a los originales, igual que al soltarlos. <kbd>Esc</kbd> o un clic en el centro cancela.

**Tras una conversión**: haz clic en el círculo en los segundos siguientes para mostrar el resultado; mantén pulsado y arrastra el círculo para moverlo a cualquier sitio. Una burbuja junto al círculo explica los fallos archivo por archivo, y lo que una compresión ganó y lo que costó.

**Barra de menús / bandeja**

| Elemento | Qué hace |
|---|---|
| Show / Hide flipfile | Trae la ventana al frente, o la oculta |
| Keep on Top | El círculo se queda por encima de las demás ventanas |
| Show in Dock | *(macOS)* Desmárcalo para tener flipfile solo en la barra de menús, fuera del Dock y de Cmd+Tab |
| Ring Workshop… | Personaliza los anillos, los perfiles de trabajo y, en macOS, el Ring Look |
| Recent Conversions | Los 10 últimos resultados; haz clic en uno para mostrarlo. *Clear History* vacía la lista |
| Undo Last Conversion | Mueve los últimos resultados a la **Papelera**, así que aún se pueden recuperar |
| Resize, Quality | Valores predeterminados para cada conversión (abajo) |
| Check for Updates… | Busca ahora una versión nueva |
| Quit flipfile | Cierra la aplicación |

En macOS el icono se adapta a barras de menús claras y oscuras; en Windows el clic izquierdo muestra/oculta y el derecho abre el menú; en Linux el menú es la única entrada.

**Tamaño y calidad predeterminados para cada conversión** (menú de la bandeja):

| Resize | Quality *(JPG, AVIF, PDF)* |
|---|---|
| Original Size *(predeterminado)* | Best (95%) |
| 50% | High (90%) *(predeterminado)* |
| Max 3840 px (4K) | Balanced (80%) |
| Max 1920 px (Full HD) | Smaller File (65%) |
| Max 1280 px (HD) | |
| Max 800 px | |

Si los cambias, el círculo muestra una pequeña etiqueta como `1080p · 80%`. Las imágenes nunca se agrandan. Los **tamaños predefinidos** del anillo ⌥ / Alt redimensionan una foto en su propio formato si la sueltas directamente sobre ellos; o apunta a uno, suelta la tecla y luego suelta sobre un formato para redimensionar *y* convertir.

</details>

<br>

<a id="supported-formats"></a>

## Formatos compatibles

Más de **150 formatos, herramientas y conversiones**, todo procesado en tu equipo.

<details open>
<summary><b>📸 Fotos e imágenes</b></summary>

| Formato | Extensiones | Lectura | Escritura | Notas |
|---|---|:---:|:---:|---|
| **JPEG / JPG** | `.jpg`, `.jpeg` | ✓ | ✓ | Resolución de color completa en High/Best; ajuste MS-SSIM para las calidades que priorizan el tamaño |
| **PNG** | `.png` | ✓ | ✓ | Sin pérdida; optimización `oxipng` multinúcleo en Compress y Lossless |
| **WebP** | `.webp` | ✓ | ✓ | Con pérdida (según Quality) con ajuste para capturas, o sin pérdida |
| **HEIC / HEIF** | `.heic`, `.heif` | ✓ | ✓ *(macOS)* | Display P3 / sRGB; codificación por hardware en macOS |
| **AVIF** | `.avif` | ✓ | ✓ | Compresión AV1; el codificador de macOS, rav1e en los demás |
| **TIFF** | `.tiff`, `.tif` | ✓ | ✓ | Deflate sin pérdida en Compress |
| **BMP** | `.bmp` | ✓ | ✓ | 24 bits si no hay alfa |
| **GIF** | `.gif` | ✓ | ✓ | Un fotograma; varias fotos → GIF animado |
| **Windows ICO** | `.ico` | ✓ | ✓ | 16–256 px en un solo icono |
| **Apple ICNS** | `.icns` | — | ✓ | Tamaños retina de 16–1024 px |
| **SVG** | `.svg` | — | ✓ | SVG que envuelve datos PNG sin pérdida |
| **TGA** | `.tga` | ✓ | ✓ | Texturas de juegos y VFX, 24/32 bits |
| **OpenEXR** | `.exr` | ✓ | ✓ | HDR en coma flotante de 32 bits |
| **Radiance HDR** | `.hdr` | ✓ | ✓ | HDR RGBE |
| **QOI** | `.qoi` | ✓ | ✓ | Sin pérdida y rápido |
| **JPEG XL** | `.jxl` | ✓ | ✓ | Lectura con y sin pérdida en todos los sistemas; escritura sin pérdida |
| **Netpbm PPM** | `.ppm` | ✓ | ✓ | Portable Pixmap |
| **Photoshop PSD** | `.psd` | ✓ *(códec del SO)* | — | Imagen acoplada |
| **JPEG 2000** | `.jp2`, `.j2k` | ✓ *(códec del SO)* | — | |
| **Camera RAW** | `.dng`, `.cr2`, `.cr3`, `.nef`, `.arw`, `.orf`, `.rw2`, `.raf` | ✓ *(códec del SO)* | — | Canon, Nikon, Sony, Apple, Fuji, Olympus, Panasonic |

</details>

<details>
<summary><b>✨ Herramientas de foto</b></summary>

| Herramienta | Porción | Qué hace |
|---|---|---|
| **Niveles de compresión** | Anillo ⌥ / Alt | Light · Balanced · Strong · Extreme, con el tamaño visible antes de soltar |
| **Compresión a un tamaño** | `1 MB` · `500 KB` · `200 KB` · `100 KB` | Queda estrictamente por debajo del tamaño, bajando la calidad y luego la resolución si hace falta |
| **Lossless / Auto** | `Lossless` · `Auto` | `oxipng` / WebP sin pérdida / Deflate sin cambiar un solo píxel, o un archivo más pequeño automático |
| **AI Upscale** | `Upscale ›` `Photo` · `Text` · `Plain` (2× / 4×) | Photo: textura y caras, sus colores un poco más frescos; Text: la escritura leída y reescrita nítida; Plain: solo más grande. Mismo formato, hasta 200 MP |
| **AI Colorize** | `Colorize` | Una foto en blanco y negro o sepia coloreada (DDColor), mismo tamaño y formato |
| **Quitar el fondo** | `Remove BG` *(macOS 14+)* | El sujeto sobre un PNG transparente con macOS Vision |
| **Transformar** | `Rotate` · `Flip` · `B&W` | Girar 90°/180°, voltear, escala de grises, en el propio formato del archivo |
| **Square 1:1** | `Square 1:1` | Rellena hasta un cuadrado sin recortar (blanco en JPG/BMP, transparente en los demás) |
| **GIF animado** | `GIF anim` | Varias fotos → un GIF en bucle |
| **Slides** | `Slides` | Una foto → una diapositiva 16:9; varias → una presentación |
| **Limpiar metadatos** | `Clean EXIF` | Elimina EXIF, GPS, XMP, IPTC y comentarios; sin pérdida en JPG y PNG, se conservan los perfiles de color |

</details>

<details>
<summary><b>📄 Documentos y Office</b></summary>

| Formato | Extensiones | Lectura | Escritura | Notas |
|---|---|:---:|:---:|---|
| **PDF** | `.pdf` | ✓ | ✓ | Typst y PDFium integrados; → Word editable, diapositivas o imágenes (200 ppp); varios PDF y fotos → un PDF combinado |
| **Word** | `.docx` | ✓ | ✓ | Diseño, tablas, estilos, imágenes; → PDF, PPTX, MD, TXT, HTML, RTF, EPUB, ODT |
| **WORD OCR** | escaneos y fotos → `.docx` | ✓ | ✓ | macOS Vision / OCR de Windows, el escaneo se conserva como fondo |
| **Word antiguo** | `.doc`, `.dot` | ✓ | — | Mediante Word o LibreOffice si están instalados |
| **PowerPoint** | `.pptx`, `.ppsx`, `.pptm`, `.potx` | ✓ | ✓ | → PDF, imágenes, documento de Word, esquemas; cualquier cosa → diapositivas |
| **PowerPoint antiguo** | `.ppt`, `.pps`, `.pot`, `.odp` | ✓ | — | Mediante PowerPoint o LibreOffice (esquemas de `.odp` integrados) |
| **Markdown / TXT / HTML / RTF / EPUB / ODT** | `.md`, `.txt`, `.html`, `.rtf`, `.epub`, `.odt` | ✓ | ✓ | En cualquier dirección, y → Word, PDF, diapositivas |
| **AI Summary** *(macOS)* | cualquier documento, escaneo o grabación | ✓ | `.md` | Apple Intelligence en este Mac |

</details>

<details>
<summary><b>📊 Hojas de cálculo y datos</b></summary>

| Formato | Extensiones | Lectura | Escritura | Notas |
|---|---|:---:|:---:|---|
| **Excel** | `.xlsx`, `.xlsm` | ✓ | ✓ | Imprime cada hoja en PDF con los formatos numéricos de Excel |
| **Excel y Calc antiguos** | `.xls`, `.xlt`, `.ods` | ✓ | — | Mediante Excel o LibreOffice |
| **CSV / TSV** | `.csv`, `.tsv`, `.tab` | ✓ | ✓ | Separador detectado; se conservan los ceros a la izquierda |
| **JSON / YAML / XML** | `.json`, `.yaml`, `.yml`, `.xml` | ✓ | ✓ | Registros ⇄ tablas |
| **SQL** | `.sql` | — | ✓ | `CREATE TABLE` + `INSERT INTO` a partir de cualquier tabla |
| **Tablas Markdown** | `.md` | ✓ | ✓ | Al estilo de GitHub |

</details>

<details>
<summary><b>🎬 Vídeo, 🎵 audio y 🎙️ voz</b></summary>

| Formato / herramienta | Lectura | Escritura | Notas |
|---|:---:|:---:|---|
| **MP4** (H.264 + AAC), **MOV**, **WEBM** (VP9 + Opus), **MKV**, **AVI**, **FLV** | ✓ | ✓ | |
| **Clip GIF** | ✓ | ✓ | 12 fps, escalado con Lanczos |
| **Compress** (niveles o Video → Tools), **Mute**, **Extraer audio**, **1080p**, **720p** | ✓ | ✓ | Mute y Compress integrados en macOS y Windows |
| **MP3**, **WAV**, **M4A (AAC)**, **FLAC**, **OGG**, **AIFF**, **OPUS**, **AAC**, **CAF**, **ALAC**, **WMA** | ✓ | ✓ | Suelta un vídeo para extraer su banda sonora |
| **Subtítulos / transcripciones** | grabaciones y vídeos | SRT · VTT · ASS · LRC · SBV · TXT · DOCX · MD | Whisper `small`, 99 idiomas |
| **Archivos de subtítulos** | SRT · VTT · ASS/SSA · LRC · SBV | SRT · VTT · ASS · LRC · SBV · TXT · DOCX · MD | Se convierten, no se transcriben |

*Se usa `ffmpeg` si está instalado (todos los formatos y herramientas). Sin él: macOS gestiona WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF, MP4, MOV, Mute, 1080p, 720p y Compress; Windows gestiona MP4, Mute, 1080p, 720p y Compress; Linux necesita `ffmpeg` para vídeo y audio. Los subtítulos y las transcripciones leen el sonido por sí mismos en todos los sistemas.*

</details>

<details>
<summary><b>🗂️ Archivos comprimidos</b></summary>

| Formato | Extensiones | Lectura | Escritura | Notas |
|---|---|:---:|:---:|---|
| **ZIP** | `.zip`, `.zipx` | ✓ | ✓ | Deflate en todos los núcleos; lee Deflate64, BZip2, LZMA, XZ, Zstandard, PPMd |
| **7-Zip** | `.7z` | ✓ | ✓ | LZMA2, sólido, en todos los núcleos; lee LZMA, BZip2, Deflate, PPMd, Zstandard |
| **TAR** | `.tar` | ✓ | ✓ | GNU y POSIX, nombres largos, enlaces |
| **TAR.GZ / .XZ / .ZST / .BZ2 / .LZ** | `.tar.gz`, `.tgz`, `.tar.xz`, `.txz`, `.tar.zst`, `.tar.bz2`, `.tar.lz` | ✓ | ✓ *(no LZ)* | XZ y Zstandard en todos los núcleos |
| **Archivos comprimidos sueltos** | `.gz`, `.xz`, `.zst`, `.bz2`, `.lz` | ✓ | — | `server.log.gz` → `server.log` |
| **RAR, ISO, CAB, XAR, CPIO, DEB, .Z** | `.rar`, `.iso`, `.cab`, … | ✓ | — | Con el compresor del propio sistema (bsdtar); RAR en macOS y Windows 11 |
| **Fuentes** | `.ttf`, `.otf`, `.woff`, `.woff2` | ✓ | ✓ | WOFF2 con la transformación glyf; las tablas se conservan tal cual |

</details>

<details>
<summary><b>Dónde se guardan los resultados</b></summary>

flipfile **nunca sobrescribe** un archivo. Si un nombre ya existe, se añade `_2`, `_3`, ….

| Acción | Resultado |
|---|---|
| Convertir `photo.png` a JPG | `photo_converted.jpg` (junto al original) |
| Varias imágenes o PDF → PDF / varias imágenes → PowerPoint | `firstfile_merged.pdf` / `firstimage_merged.pptx` |
| Word / Excel / PowerPoint → PDF | `report_converted.pdf` |
| PDF → Word | `report_converted.docx` |
| PDF o Word de varias páginas → PNG | carpeta `document_pages/` con `page-01.png`, … |
| Niveles de compresión, tamaño objetivo, sin pérdida | `photo_compressed.jpg` · `photo_200kb.jpg` · `photo_lossless.png` |
| AI upscale | `photo_2x.jpg` / `photo_4x.jpg` |
| Quitar el fondo / limpiar metadatos | `photo_nobg.png` / `photo_clean.jpg` |
| Girar / voltear / escala de grises / cuadrado | `photo_rotated.jpg` · `photo_flipped.jpg` · `photo_grayscale.jpg` · `photo_square.jpg` |
| Varias imágenes → GIF animado | `firstimage_animated.gif` |
| Vídeo → GIF / Mute / 1080p | `clip_animated.gif` · `clip_muted.mp4` · `clip_1080p.mp4` |
| Transcribe → SRT / VTT / TXT / Word / MD | `clip.srt` · `clip.vtt` · `clip_transcript.txt` · `clip_transcript.docx` · `clip_transcript.md` |
| AI Summary | `report_summary.md` |
| Files → ZIP / 7Z / TAR.GZ | `Photos.zip` (una carpeta) · `report.zip` (un archivo) · `Archive.zip` (varios) |
| Extract | el archivo o la carpeta que contiene, o una carpeta con el nombre del archivo comprimido |
| PDF → Split / Rotate / Images / Unlock | carpeta `report_pages/` · `report_rotated.pdf` · carpeta `report_images/` · `report_unlocked.pdf` |
| Fuente → WOFF2 / WOFF / TTF | `Brand.woff2` · `Brand.woff` · `Brand.ttf` (mismo nombre, al lado) |
| Archivo de subtítulos → otro formato | `film.vtt` · `film.ass` · `film.lrc` · `film_transcript.txt` |
| Imagen pegada del portapapeles | `~/Downloads/Clipboard 2026-10-20 at 14.03.12.png` |

</details>

<details>
<summary><b>Notas por plataforma</b></summary>

| | macOS | Windows | Linux |
|---|---|---|---|
| Entrada HEIC / AVIF | Integrado (ImageIO) | **HEIF Image Extensions** gratuitas (y **AV1 Video Extension** para AVIF) de Microsoft Store; flipfile avisa si faltan | Aún no compatible |
| Salida HEIC | ✓ | — | — |
| Anillo de compresión ⌥ / Alt | ✓ | ✓ | Ajustes en el menú de la bandeja |
| Vídeo sin `ffmpeg` | MP4, MOV, Mute, 1080p, 720p, Compress | MP4, Mute, 1080p, 720p, Compress | Necesita `ffmpeg` |
| Audio sin `ffmpeg` | WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF | Solo niveles de compresión | Necesita `ffmpeg` |
| Remove BG | macOS 14+ | — | — |
| WORD OCR | Vision | Windows.Media.Ocr | — |
| AI Summary | macOS 26 + Apple Intelligence | — | — |
| AI Upscale | Neural Engine + GPU | GPU DirectX 12 (DirectML) | CPU |
| Reescritura de Upscale Text | Vision OCR | Windows.Media.Ocr | — (ampliado fielmente) |
| Transcribe | GPU en Apple silicon | CPU | CPU (AVX2) |
| Efecto cristal | Liquid Glass nativo (macOS 26+), desenfoque antes | Casi opaco (CSS) | Casi opaco (CSS) |

</details>

<br>

<a id="privacy--security"></a>

## Privacidad y seguridad

flipfile funciona **sin conexión**: los archivos nunca salen de tu ordenador, no hay cuenta ni telemetría. La única petición de red automática es la búsqueda de actualizaciones, que lee `latest.json` de las GitHub Releases de este repositorio y no envía nada sobre ti ni sobre tus archivos; una actualización solo se instala si lleva la firma del mantenedor. Aparte de eso, solo se descarga de Hugging Face el modelo de traducción de Translate, si lo pides en el Ring Workshop. Los resúmenes de IA los escribe el modelo **en el dispositivo** de Apple Intelligence, y la transcripción y la ampliación usan modelos incluidos, así que tampoco ahí se sube nada.

<details>
<summary><b>Datos guardados, en detalle</b></summary>

Dos archivos pequeños en la carpeta de datos de la aplicación:

| Archivo | Contenido |
|---|---|
| `history.json` | Rutas de tus últimas 50 conversiones (para *Recent Conversions* y *Undo*) |
| `settings.json` | Tus opciones de Resize y Quality, Keep on Top y Show in Dock |

| SO | Carpeta de datos de la aplicación |
|---|---|
| macOS | `~/Library/Application Support/com.satria.flipfile/` |
| Windows | `%APPDATA%\com.satria.flipfile\` |
| Linux | `~/.local/share/com.satria.flipfile/` |

La disposición del Ring Workshop, los perfiles de trabajo y el Ring Look se guardan en el almacenamiento propio de la ventana de la aplicación (`localStorage`) en tu ordenador. Las imágenes pegadas del portapapeles se escriben primero en la carpeta de caché de la aplicación; esa copia se sustituye en el siguiente pegado y se borra en cada arranque. *Clear History* en el menú de la bandeja vacía `history.json`. Los archivos que arrastras sobre la ventana pueden leerse para estimar su tamaño comprimido, pero nunca se convierten ni se escribe junto a ellos antes de que los sueltes.

</details>

<details>
<summary><b>Seguridad, capa a capa</b></summary>

flipfile abre archivos de cualquier procedencia, así que está hecho para seguir siendo seguro aunque algo falle en una capa.

| Capa | Protección |
|---|---|
| **Content Security Policy** (`tauri.conf.json`) | La interfaz solo puede ejecutar los propios archivos de script, estilo y fuente de la aplicación. Sin `eval`, sin scripts ni controladores de eventos en línea, sin imágenes, marcos ni peticiones de red remotas. `default-src 'none'`. |
| **CSP del servidor de desarrollo** (`vite.config.ts`) | `tauri dev` recibe la misma política del servidor de desarrollo de Vite (salvo los scripts/estilos en línea, que necesita la recarga en caliente). |
| **Prototipos congelados** | `freezePrototype` bloquea ataques de contaminación de prototipos en el webview. |
| **Capacidades de mínimo privilegio** (`capabilities/`) | La interfaz solo puede escuchar eventos, leer el factor de escala, mover la ventana, mostrar un archivo y llamar a los comandos propios de flipfile. El panel de resumen y la burbuja de notificación solo pueden hacer su propio trabajo. Todo lo demás se rechaza. |
| **Comandos de la aplicación bajo la ACL** (`build.rs`) | Los comandos propios de flipfile se declaran en un `AppManifest`, así que las capacidades se les aplican igual que a los comandos de plugins. |
| **Solo archivos autorizados por el usuario** (`src-tauri/src/state/grants.rs`) | El backend solo convierte archivos que el usuario ha soltado o pegado de verdad, registrados desde el evento nativo antes de que la interfaz los vea. La carpeta de salida se decide en Rust, nunca en la interfaz. |
| **Comprobación de entradas** | Los nombres de las imágenes pegadas se sanean; los valores de geometría de la ventana se comprueban por rango. |
| **Decodificación con memoria segura** | Las imágenes se decodifican en Rust; HEIC/AVIF las decodifica el sistema operativo; los PDF, PDFium, fijado a una versión conocida. |
| **Descargas fijadas** (`scripts/fetch-*.mjs`) | PDFium, los modelos de IA y ONNX Runtime se fijan por SHA-256 y se vuelven a comprobar en cada compilación; cualquier diferencia detiene la compilación. |
| **Las aplicaciones de Office se ejecutan con seguridad** (`src-tauri/src/office/apps.rs`) | Las rutas de archivo se pasan como argumentos, nunca se pegan en el texto de un script; cada ejecución tiene un límite de tiempo; LibreOffice recibe un perfil privado y temporal. Los documentos de Word se leen con límites de tamaño (sin bombas zip), nunca se siguen enlaces externos y el texto se escapa antes de maquetarse. |
| **La IA en su propio proceso** (`src-tauri/intelligence/main.swift`) | Apple Intelligence se ejecuta en un pequeño ayudante, `flipfile-ai`, que recibe el texto del documento y nada más. Un modelo que se cuelga o falla no puede arrastrar consigo a la aplicación. |
| **Sin conexión** | Sin telemetría ni contenido remoto; el webview solo puede hablar con la propia aplicación. |

Descarga flipfile **solo desde las GitHub Releases de este repositorio** (o desde el tap de Homebrew y Winget, que apuntan a ellas). Para informar de una vulnerabilidad, por favor no abras una incidencia pública; consulta [SECURITY.md](SECURITY.md).

</details>

<br>

<a id="faq"></a>

## Preguntas frecuentes

<details>
<summary><b>¿flipfile es gratis de verdad?</b></summary>

Sí. Es de código abierto con licencia MIT: sin prueba, sin versión Pro, sin marca de agua, sin cuenta.

</details>

<details>
<summary><b>¿Sube mis archivos a algún sitio?</b></summary>

No. Cada conversión, compresión, ampliación, transcripción y resumen se hace en tu ordenador. Apaga el Wi-Fi y todo sigue funcionando. La única petición automática que hace es la búsqueda de actualizaciones en GitHub Releases. Solo si pides un modelo de traducción en el Ring Workshop, se descarga de Hugging Face.

</details>

<details>
<summary><b>¿Por qué la descarga ocupa unos 600 MB?</b></summary>

Lleva sus propios modelos de IA para que no haya que descargar nada después ni enviar nada a un servidor: unos 190 MB para Whisper (transcripción), unos 140 MB para la ampliación y la restauración de caras, y unos 300 MB para Upscale Photo, Upscale Text (con las fuentes libres con las que escribe) y Colorize, además de PDFium y el motor de composición Typst para los documentos de Office. En Windows y Linux incluye también ONNX Runtime.

</details>

<details>
<summary><b>¿Necesito Microsoft Office, LibreOffice o ffmpeg?</b></summary>

No para los documentos: flipfile tiene sus propios motores para Word, Excel y PowerPoint (los antiguos `.doc`/`.xls`/`.ppt` necesitan Office o LibreOffice). Para vídeo y audio depende del sistema: macOS gestiona por sí solo los formatos habituales, Windows gestiona MP4, Mute, 1080p, 720p y Compress, y Linux necesita `ffmpeg` (`sudo apt install ffmpeg`). Instalar `ffmpeg` desbloquea todos los formatos y herramientas en todas partes. Transcribe nunca lo necesita para los formatos habituales.

</details>

<details>
<summary><b>¿Por qué mi Mac o mi PC me avisa la primera vez?</b></summary>

flipfile aún no está firmado con un Apple Developer ID de pago ni con un certificado de firma de código de Windows, así que Gatekeeper y SmartScreen no reconocen al editor. No está marcado como nada; consulta [Primer arranque](#download) para el clic de una sola vez, y [Verifica tu descarga](#download) para comprobar el archivo tú mismo.

</details>

<details>
<summary><b>¿Qué funciones necesitan un Mac?</b></summary>

AI Summary necesita un Mac con Apple Intelligence (macOS 26, Apple silicon); Remove BG necesita macOS 14+; la salida HEIC es solo para macOS. WORD OCR funciona en macOS y Windows. Todo lo demás, incluidos Transcribe, AI Upscale y los niveles de compresión, funciona también en Windows. En Linux, los documentos, las fotos, Transcribe y AI Upscale funcionan sin más; el vídeo y el audio necesitan `ffmpeg`, y el anillo ⌥ / Alt aún no está (usa Resize / Quality en el menú de la bandeja).

</details>

<details>
<summary><b>¿Cómo actualizo?</b></summary>

flipfile busca actualizaciones unos segundos después de arrancar; cuando hay una, haz clic en **Update Now** en el diálogo. También puedes elegir **Check for Updates…** en el menú de la bandeja, o ejecutar `brew upgrade --cask flipfile` / `winget upgrade wcksnrdn.flipfile`. Una copia instalada desde Microsoft Store la mantiene actualizada la propia Store.

</details>

<details>
<summary><b>Algo no se convirtió. ¿Y ahora qué?</b></summary>

La burbuja junto al círculo dice qué falló y por qué, archivo por archivo. Las soluciones habituales están en [Troubleshooting](README.md#for-developers) (en inglés); si no, por favor [abre una incidencia](https://github.com/wcksnrdn/flipfile/issues) con el tipo de archivo y tu sistema operativo.

</details>

<br>

## Para desarrolladores

Cómo ejecutar, compilar y probar flipfile, la estructura del proyecto, cómo funciona, los detalles del motor de Office y la solución de problemas están en el [README en inglés](README.md#for-developers). Los informes de errores, las ideas y los pull requests son bienvenidos; lee antes [CONTRIBUTING.md](CONTRIBUTING.md).

<br>

## Agradecimientos

flipfile se apoya en un gran trabajo de código abierto: [Tauri](https://tauri.app), [Typst](https://typst.app), [PDFium](https://pdfium.googlesource.com/pdfium/) (mediante [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries)), [whisper.cpp](https://github.com/ggml-org/whisper.cpp) y [Whisper](https://github.com/openai/whisper) de OpenAI, [Silero VAD](https://github.com/snakers4/silero-vad), [Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN), [RestoreFormer++](https://github.com/wzhouxiff/RestoreFormerPlusPlus), [4xFaceUpSharpLDAT](https://github.com/Phhofm/models), [YuNet](https://github.com/opencv/opencv_zoo), [ONNX Runtime](https://onnxruntime.ai), [Symphonia](https://github.com/pdeljanov/Symphonia), [lopdf](https://github.com/J-F-Liu/lopdf), [oxipng](https://github.com/shssoichiro/oxipng), [rav1e](https://github.com/xiph/rav1e), [4xNomos8kSC](https://github.com/Phhofm/models/releases/tag/4xNomos8kSC), [FBCNN](https://github.com/jiaxi-jiang/FBCNN), [DDColor](https://github.com/piddnad/DDColor), [zip](https://github.com/zip-rs/zip2), [sevenz-rust2](https://github.com/hasenbanck/sevenz-rust2), [jxl-oxide](https://github.com/tirr-c/jxl-oxide) y [ttf-parser](https://github.com/harfbuzz/ttf-parser). Las licencias de los modelos están en [`src-tauri/models/LICENSES.md`](src-tauri/models/LICENSES.md).

<br>

<div align="center">

<img src="src-tauri/icons/128x128.png" width="64" alt="">

**flipfile** &nbsp;·&nbsp; Drop. Flip. Done.

[**Descárgalo gratis**](https://github.com/wcksnrdn/flipfile/releases/latest) &nbsp;·&nbsp; [flipfile.satria.cloud](https://flipfile.satria.cloud)

<sub>[MIT](LICENSE) © wcksnrdn</sub>

<sub>Este software se basa en parte en el trabajo del Independent JPEG Group.</sub>

</div>
