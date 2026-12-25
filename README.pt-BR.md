<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="120" alt="Ícone do flipfile">

# flipfile

### Solte. Aponte. Pronto.

**Um círculo de vidro na sua área de trabalho: esse é todo o seu conversor de arquivos.**<br>
Converta, comprima, amplie e transcreva fotos, PDF, Word, Excel, PowerPoint, dados, vídeos, áudio, digitalizações e gravações,<br>
**tudo no seu computador**.<br>
Sem upload. Sem conta. Sem espera.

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

<img src="docs/media/hero.webp" width="100%" alt="Introdução do flipfile: um cartão com uma foto HEIC cai no círculo de vidro e vira JPG, e continua virando cada vez mais rápido, deixando um cartão a cada giro, até que os cartões de todos os formatos e ferramentas formam um muro e o contador passa de 150; uma onda vira o muro e o verso dos cartões forma o logotipo e o nome do flipfile, com No uploads, No account, Free & open source; depois os cartões se dobram de volta no primeiro">

<br>

[English](README.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [Français](README.fr.md) · **Português (Brasil)** · [Bahasa Indonesia](README.id.md) · [Bahasa Melayu](README.ms.md)

[**Baixar**](#download) &nbsp;·&nbsp; [Novidades](#whats-new) &nbsp;·&nbsp; [Recursos](#features) &nbsp;·&nbsp; [Como usar](#how-to-use) &nbsp;·&nbsp; [Formatos](#supported-formats) &nbsp;·&nbsp; [Privacidade](#privacy--security) &nbsp;·&nbsp; [Perguntas frequentes](#faq) &nbsp;·&nbsp; [Site](https://flipfile.satria.cloud)

</div>

> [!NOTE]
> Esta é uma tradução do [README em inglês](README.md) e pode estar um pouco atrás dele. Os nomes de botões, menus e fatias do anel ficam em inglês, como aparecem no aplicativo.

<br>

<a id="whats-new"></a>

## Novidades da 0.16

> [!TIP]
> **PDFs pesquisáveis.** Solte um PDF digitalizado ou a foto de um documento em **Searchable** (Office → PDF Tools, macOS e Windows): ele fica com a mesma aparência, mas agora dá para pesquisar, selecionar e copiar o texto.

- **Mais ferramentas de PDF**: **Numbers** para numerar todas as páginas, **Watermark** com o texto que você quiser, e **Pages** para reordenar, girar e excluir páginas num cartão ao lado do círculo. PDFs mesclados mantêm os formulários preenchíveis e os marcadores. [Mais ↓](#office-word-excel-powerpoint)
- **Liquid glass** *(macOS)*: o círculo vira vidro transparente, e o Ring Workshop ganha vidro de verdade atrás dele.
- **Ring Look** *(macOS)*: temas de cor para o Ring Workshop (Midnight, Ocean, Violet, Rose, Sunset, Forest ou a sua própria cor), além de controles para o fosco das fatias e o escurecimento do Workshop.
- **Show in Dock** *(macOS)*: desmarque no menu da barra de menus para o flipfile ficar só na barra de menus. Pedido de [@beckermattan](https://github.com/beckermattan).

Todos os detalhes estão no [CHANGELOG](CHANGELOG.md) (em inglês).

<br>

## Por que o flipfile

<table>
<tr>
<td width="33%" valign="top">

### 🔒 Privacidade em primeiro lugar
Toda conversão acontece no seu computador. Seus arquivos nunca saem dele: sem conta, sem telemetria. Desligue o Wi-Fi e ele continua funcionando.

</td>
<td width="33%" valign="top">

### ⚡ Pronto num instante
Sem upload, sem fila, sem "seu download começa em 30 segundos". Arraste até o círculo, aponte para um formato, solte. O resultado aparece ao lado do original.

</td>
<td width="33%" valign="top">

### 🧰 Faz de tudo
Mais de 150 formatos e ferramentas: HEIC do iPhone, PDF ⇄ Word, Excel e PowerPoint → PDF, formatos de dados, vídeo, áudio, OCR, compressão, ampliação, remoção de fundo, legendas e transcrições.

</td>
</tr>
<tr>
<td width="33%" valign="top">

### ✦ IA no seu computador
**Transcribe** (Whisper), **AI Upscale** (baseado no Real-ESRGAN, com restauração de rostos) e **AI Summary** (Apple Intelligence) rodam todos localmente. Sem créditos, sem nuvem, sem marca-d'água.

</td>
<td width="33%" valign="top">

### 🖨️ Fiel ao Office
Word, Excel e PowerPoint viram PDFs iguais aos originais, **sem instalar nada**. O flipfile tem seu próprio motor de diagramação e usa o Office ou o LibreOffice se você os tiver.

</td>
<td width="33%" valign="top">

### 💸 Grátis e de código aberto
Licença MIT, compilado publicamente no GitHub Actions, com checksums e procedência de build assinada para cada instalador. Para Mac, Windows e Linux.

</td>
</tr>
</table>

<details>
<summary><b>flipfile versus conversores online</b></summary>

| | **flipfile** | Conversor online típico |
|---|---|---|
| Para onde vão seus arquivos | Para lugar nenhum: são convertidos no seu computador | Enviados para o servidor de outra pessoa |
| Exige conta | Não | Muitas vezes, para arquivos grandes |
| Limites de tempo, tamanho ou por dia no plano grátis | Nenhum | Comuns |
| Fila de espera | Nenhuma | Comum no plano grátis |
| Marcas-d'água e anúncios | Nenhum | Comuns |
| Funciona offline | Sim | Não |
| Preço | Grátis (MIT) | Assinatura depois do plano grátis |

</details>

<br>

## Na prática

<table>
<tr>
<td width="50%" valign="top">

**Arraste, aponte, solte**<br>
<sub>As fatias acendem quando você vai em direção a elas. Solte e pronto. O resultado fica ao lado do original.</sub>

<img src="docs/media/drag.webp" width="100%" alt="Uma foto HEIC é arrastada até o flipfile e solta em JPG">

</td>
<td width="50%" valign="top">

**Veja o tamanho comprimido antes**<br>
<sub>Segure ⌥ Option / Alt enquanto arrasta: escolha um nível e veja o novo tamanho antes de soltar.</sub>

<img src="docs/media/compress.webp" width="100%" alt="O Option mostra o anel de compressão, e uma foto fica 85% menor">

</td>
</tr>
<tr>
<td width="50%" valign="top">

**Em lote, de uma vez**<br>
<sub>Selecione dez fotos e solte todas juntas; elas saem uma a uma.</sub>

<img src="docs/media/batch.webp" width="100%" alt="Dez fotos convertidas para WEBP de uma vez, cada uma com um visto">

</td>
<td width="50%" valign="top">

**PDF → Word editável**<br>
<sub>Tabelas, colunas, cabeçalhos e imagens reconstruídos, não colados como imagem.</sub>

<img src="docs/media/pdf.webp" width="100%" alt="Um PDF convertido e aberto no Word, com uma tabela e duas colunas destacadas">

</td>
</tr>
<tr>
<td width="50%" valign="top">

**Digitalizações e fotos → texto**<br>
<sub>O WORD OCR lê recibos e páginas digitalizadas com o reconhecimento de texto do seu próprio computador.</sub>

<img src="docs/media/ocr.webp" width="100%" alt="A foto de um recibo vira um documento Word editável">

</td>
<td width="50%" valign="top">

**Funciona offline**<br>
<sub>Desligue o Wi-Fi e continue convertendo. Nada é enviado.</sub>

<img src="docs/media/offline.webp" width="100%" alt="O Wi-Fi é desligado pela barra de menus">

</td>
</tr>
</table>

<br>

<a id="features"></a>

## Recursos

| | Recurso | O que faz | Sistemas |
|---|---|---|---|
| 🗜️ | [**Níveis de compressão**](#compress-levels) | 4 níveis para fotos, PDFs, Word/Excel/PowerPoint, OpenDocument, EPUB, GIFs, vídeos e gravações, com o tamanho antes de soltar | macOS · Windows *(Linux: predefinições no menu)* |
| 🎙️ | [**Transcribe**](#transcribe) | Gravações e vídeos → legendas SRT/VTT/ASS, letras sincronizadas LRC, ou transcrição em TXT, Word ou Markdown, em 99 idiomas; também converte arquivos de legenda entre formatos | macOS · Windows · Linux |
| 🗂️ | [**Arquivos compactados**](#archives) | Arquivos e pastas → ZIP, 7Z, TAR.GZ, TAR.XZ, TAR.ZST, TAR.BZ2; extrai ZIP, 7Z, RAR, TAR, GZ, ISO e mais; converte entre formatos | macOS · Windows · Linux |
| 🔤 | [**Fontes**](#fonts) | TTF/OTF ⇄ WOFF ⇄ WOFF2, com todas as tabelas preservadas | macOS · Windows · Linux |
| 🔍 | [**AI Upscale**](#ai-upscale) | Fotos 2× e 4× com texturas reais e rostos em HD, cores intactas; documentos e capturas de tela com o texto redigitado nítido; colorização de preto e branco | macOS · Windows · Linux |
| ✦ | [**AI Summary**](#ai-summary) | Explica qualquer documento ou gravação: título, pontos-chave, números, tarefas, com perguntas e respostas | macOS 26 com Apple Intelligence |
| 📄 | [**Office**](#office-word-excel-powerpoint) | Word ⇄ PDF, Excel → PDF, PowerPoint ⇄ PDF/Word/imagens, qualquer coisa → slides | macOS · Windows · Linux |
| 🔤 | [**WORD OCR**](#office-word-excel-powerpoint) | Documentos digitalizados e fotos → Word editável | macOS · Windows |
| 🎨 | [**Photo Editor**](#photo-editor) | Ajustes, looks, recorte, rotação, espelhamento e redimensionamento ao lado do círculo, salvo em resolução total | macOS · Windows · Linux |
| 🖼️ | [**Fotos**](#photos) | 20 formatos de imagem, incluindo HEIC, AVIF, JPEG XL, EXR e RAW, além de remoção de fundo, transformações, quadrado, GIF, ICO/ICNS | macOS · Windows · Linux |
| 🎬 | [**Vídeo e áudio**](#video--audio) | MP4, MOV, WEBM, MKV, AVI, FLV, clipes GIF, tirar o som, extrair áudio, 1080p/720p, 11 formatos de áudio | macOS · Windows · Linux *(alguns com `ffmpeg`)* |
| 🧩 | [**Ring Workshop**](#make-it-yours) | Reorganize os anéis, crie os seus, troque de perfil de espaço de trabalho | macOS · Windows · Linux |

<a id="compress-levels"></a>

### Níveis de compressão

Segure <kbd>⌥ Option</kbd> (macOS) ou <kbd>Alt</kbd> (Windows) enquanto arrasta. O anel mostra quatro níveis de compressão, **Light · Balanced · Strong · Extreme**, e as predefinições de tamanho **50% · 1080p · 720p · Original**. Aponte para um nível e o círculo diz o resultado **antes de você soltar**, por exemplo `4.2 MB → 610 KB` ou `−85% · Fine detail softens · max 1920 px`, e cada fatia de nível mostra o tamanho estimado. Você também pode colocar esses níveis em qualquer anel pelo **Ring Workshop** (categoria *Compress*), e lá eles mostram os mesmos tamanhos sem precisar segurar tecla nenhuma.

| Nível | Foto | PDF *(suas imagens; o texto continua nítido e selecionável)* | Word, Excel, PowerPoint, OpenDocument *(suas imagens, no tamanho exibido)* | EPUB | GIF animado | Vídeo (MP4) | Gravação (M4A) |
|---|---|---|---|---|---|---|---|
| **Light** | Igual a olho nu | imagens a 200 dpi | imagens a 200 dpi | imagens até 2400 px | todos os quadros, cores exatas | igual a olho nu, até 1080p | 160 kbps |
| **Balanced** | Quase impossível notar | imagens a 150 dpi | imagens a 150 dpi | imagens até 1800 px | menos cores | um pouco mais suave, até 1080p | 128 kbps |
| **Strong** | Os detalhes finos suavizam, até 1920 px | imagens a 110 dpi | imagens a 110 dpi | imagens até 1400 px | até 480 px | mais suave, 720p | 96 kbps |
| **Extreme** | Visivelmente mais suave, até 1280 px | imagens a 72 dpi | imagens a 72 dpi | imagens até 1000 px | metade dos quadros, até 320 px | blocos em movimento, 480p | 48 kbps mono |

- **Documentos continuam documentos**: um `.docx` volta como `.docx`, com texto, estilos, equações, gráficos, macros e layout intactos. Como o *Compactar Imagens* do Word, cada imagem é reduzida à resolução do nível para o tamanho em que aparece no documento, incluindo o recorte. Fotos coladas como PNG viram JPEG a partir do Balanced (capturas de tela e imagens transparentes continuam PNG), e vídeos e gravações dentro de uma apresentação recebem a taxa de bits do nível. Funciona com DOCX, XLSX, PPTX (incluindo com macros e modelos), ODT, ODS, ODP, ODG e EPUB. Documentos assinados não são alterados, porque qualquer mudança quebraria a assinatura. Os antigos `.doc`, `.xls` e `.ppt` precisam ser salvos antes no formato novo.
- **GIFs continuam animados**: cada quadro guarda só o que muda, com uma paleta compartilhada quando fica menor.
- **Camera RAW, PSD e JPEG 2000** viram JPG em todos os níveis no macOS e no Windows (`CR2 → JPG`).
- **Medido, não chutado**: fotos, PDFs, documentos e GIFs são realmente comprimidos na memória para saber o tamanho. Vídeos e gravações (inclusive os de uma apresentação) são calculados pela duração (`≈`, com margem de uns 5% para vídeo no Mac).
- **Nunca maior**: um arquivo que não pode diminuir é copiado e mostra "Already compact". Os resultados ficam ao lado do original como `name_compressed.ext`.
- **O formato original quando ele ganha**: JPG, WebP, AVIF e HEIC mantêm o formato. PNG e TIFF continuam sem perdas no Light e viram JPG (ou WebP, se forem transparentes) a partir do Balanced, e o flipfile avisa (`PNG → JPG`).
- **Nativo no macOS e no Windows**: vídeos e gravações são recodificados com `ffmpeg` se você tiver, senão com AVFoundation no macOS (codificador de hardware: um vídeo 1080p de 47 segundos em 2 a 8 segundos) e Media Foundation no Windows. O Linux precisa do `ffmpeg`. Vídeos verticais continuam verticais.
- **Um balão com o resumo**: depois de soltar, um balão mostra o tamanho, a economia, os **ganhos** (espaço liberado, limites de upload ou anexo em que ele agora cabe) e as **perdas**, com um botão para abrir o resultado.

> No Windows, segurar Alt ao arrastar do Explorador de Arquivos normalmente pede para "criar atalho", mas o flipfile só lê o arquivo arrastado: ele nunca move, vincula ou altera o seu original. O Linux não tem o anel Option/Alt (no Wayland, um app não consegue ler uma tecla pressionada enquanto outro app está em foco); adicione os níveis a um anel pelo Ring Workshop.

<a id="transcribe"></a>

### Transcribe

Solte uma aula, uma reunião, um áudio de WhatsApp ou um vídeo em **Music → Transcribe** (ou **Video → Tools → Subtitles**) e o flipfile escreve o que foi dito, no idioma falado.

- **Legendas**: **SRT**, **VTT** ou **ASS**, com o mesmo nome do vídeo (`lecture.mp4` → `lecture.srt`) para os players carregarem sozinhos. Uma frase por legenda, as longas divididas depois de uma vírgula, nunca mais de duas linhas nem de 7 segundos.
- **Letras sincronizadas**: **LRC** para players de música, uma linha por frase (`song.mp3` → `song.lrc`).
- **E os seus arquivos de legenda**: solte um `.srt`, `.vtt`, `.ass`, `.ssa`, `.lrc` ou um `.sbv` do YouTube no mesmo anel e ele é convertido, não transcrito, mantendo as quebras de linha e o itálico. Lê UTF-8, UTF-16 e as codificações antigas do Windows.
- **Transcrição**: **TXT**, **Word** ou **Markdown**, em parágrafos curtos com marcação de tempo a cerca de um terço de segundo da primeira palavra (`meeting_transcript.docx`).
- **Só a fala**: silêncio, música e ruído são removidos antes (Silero VAD), para que um minuto calmo ou uma música nunca virem frases inventadas.
- **Qualquer gravação**: MP3, M4A, WAV, FLAC, OGG, áudios Opus, AIFF, CAF e o som de MP4, MOV, MKV e WebM são lidos pelo próprio flipfile; outros formatos usam o seu sistema ou o `ffmpeg`. Até 5 horas.
- **99 idiomas**, detectados automaticamente: indonésio, inglês, javanês, malaio, japonês e mais. Ele escreve o que ouve, então nomes e termos técnicos podem sair escritos de ouvido.
- **Depois, o essencial**: num Mac com Apple Intelligence, solte uma gravação em **AI ✦** para ter a transcrição e o resumo de uma vez.
- **Privado e rápido**: o modelo `small` do [Whisper](https://github.com/openai/whisper) da OpenAI (cerca de 190 MB, incluído no flipfile) roda com o [whisper.cpp](https://github.com/ggml-org/whisper.cpp) na GPU dos Macs com Apple Silicon e no processador nos outros. O círculo mostra o progresso.

<sub>macOS 13 Ventura ou mais recente, Windows 10 ou mais recente, Linux (com um processador x86-64 compatível com AVX2, de 2013 ou mais recente).</sub>

<a id="ai-upscale"></a>

### AI Upscale

Solte uma imagem em **Upscale** (*Photo → Tools*) e escolha o tipo. Uma foto e um texto precisam de coisas opostas: a foto quer detalhes inventados, o texto nunca pode ganhar uma letra inventada. Por isso há três tipos:

- **Photo 2× · 4×**: sua foto, maior *e* mais bonita, com as cores da sua própria foto.
  - **Suas cores, um pouco mais vivas**: as cores são as da sua foto. Tons apagados ganham um pouco de vida e a imagem toda um pouco de clareza, sem nunca mudar o matiz.
  - **Nítido e natural de perto**: uma mistura de [Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN) x4plus e [4xNomos8kSC](https://github.com/Phhofm/models/releases/tag/4xNomos8kSC) (um x4plus treinado de novo com fotos reais). Folhagem, tecido e pele continuam nítidos e com cara de foto no zoom, os artefatos de JPEG somem e uma foto levemente desfocada fica mais nítida.
  - **Rostos em HD**: cada rosto é encontrado (Vision no Mac, [YuNet](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet) nos outros) e redesenhado pelo [4xFaceUpSharpLDAT](https://github.com/Phhofm/models/releases/tag/4xFaceUpDAT_Series): olhos, cílios, sobrancelhas, cabelo e pele nítidos, com óculos, acessórios e os traços da pessoa intactos. Rostos pequenos ou danificados são antes restaurados pelo [RestoreFormer++](https://github.com/wzhouxiff/RestoreFormerPlusPlus).
- **Text 2× · 4×**: documentos, capturas de tela, conversas e cartazes. Ele lê o texto (Vision no Mac, o OCR nativo no Windows) e **redigita** cada palavra segura, nítida, na fonte, tamanho, peso e cor de tinta mais próximos, sobre o fundo real da imagem (a linha azul de uma tabela continua azul). O granulado de JPEG é limpo antes ([FBCNN](https://github.com/jiaxi-jiang/FBCNN)) e formas e linhas são ampliadas com fidelidade. Uma palavra só é redigitada quando duas leituras concordam e ela é real (ou um número, uma data, um endereço). Palavras incertas, letras decorativas e texto minúsculo ficam com os próprios pixels, mais nítidos; ele nunca inventa uma palavra.
- **Plain 2× · 4×**: só maior, com texturas e rostos, sem nunca mudar uma cor.

Para colorir uma foto em preto e branco ou sépia, solte-a em **Colorize** (*Photo → Tools*). O [DDColor](https://github.com/piddnad/DDColor) adiciona as cores, enquanto a luz, as sombras e os detalhes continuam os da foto. Uma foto que já é colorida fica como está.

O resultado mantém o formato (`photo_2x.jpg` continua JPG, `logo_4x.png` mantém a transparência) até **200 MP** e roda no seu hardware: o Neural Engine e a GPU de um Mac, qualquer GPU DirectX 12 no Windows (DirectML), o processador no Linux.

O Upscale Photo desenha detalhes plausíveis; ele não recupera o que a câmera nunca capturou. O Upscale Text redigita as palavras, então a fonte é a open font ou a fonte do sistema mais próxima, não necessariamente a original.

<sub>O Upscale Text redigita as palavras no macOS e no Windows. No Linux (ainda sem OCR do sistema), ele amplia e limpa o texto com fidelidade.</sub>

<a id="ai-summary"></a>

### AI Summary

Sem tempo para ler um relatório de 40 páginas? Solte em **AI ✦** no saguão. Um painel de vidro se abre ao lado do círculo e a **Apple Intelligence** explica ali mesmo: que tipo de documento é, um título, a coisa mais importante, os pontos-chave, os números que importam (valores, datas, prazos), as tarefas com quem faz o quê e quando, e os assuntos.

- **Qualquer documento**: PDF, Word, PowerPoint, Excel, Markdown, páginas da web, e-books, digitalizações e fotos de texto, e até gravações e vídeos (transcritos antes).
- **Até os longos**: ele lê parte por parte e mostra as anotações enquanto avança. Num livro, primeiro se concentra nos trechos mais importantes.
- **Pergunte o que quiser**: digite uma pergunta, ou toque numa sugerida, e a resposta vem do próprio documento (ou ele diz com sinceridade que o documento não fala disso).
- **No seu idioma**: escrito no idioma do documento, traduzido para o idioma do seu Mac com um clique, e de volta.
- **Guarde**: copie (`⌘C`) ou salve ao lado do arquivo como `name_summary.md` (`⌘S`).

<sub>Exige um Mac com Apple Silicon e macOS 26 ou mais recente, com a Apple Intelligence ativada. Nos outros, a fatia simplesmente não aparece.</sub>

<a id="office-word-excel-powerpoint"></a>

### Office: Word, Excel, PowerPoint

<img align="right" src="docs/media/excel-to-pdf.webp" width="44%" alt="Uma demonstração de resultados impressa do Excel pelo flipfile, com formato contábil em rupias e totais com sublinhado duplo">

- **Word → PDF** com a mesma paginação do Word, e **PDF → Word** editável (tabelas de verdade, colunas, cabeçalhos, rodapés, números de página automáticos).
- **Excel → PDF** como o Excel imprime: configuração de página, linhas de título repetidas, células mescladas, logotipos e **os números como o Excel os mostra**, incluindo formatos contábeis e em rupias, com os separadores da sua região.
- **PowerPoint → PDF / imagens / folheto do Word** com as anotações do orador, e **qualquer coisa → PowerPoint**: PDFs, fotos, documentos e tabelas viram slides.
- **Mesclar PDFs**: solte vários PDFs (e fotos, se quiser) em **PDF** para ter um só PDF, na ordem em que você soltou. As páginas são copiadas como estão, então o texto continua texto, e uma foto vira uma página do tamanho dos documentos ao redor.
- **WORD OCR**: um documento digitalizado ou uma foto vira um Word editável, lido pelo reconhecimento de texto do seu próprio computador. A digitalização fica atrás do texto, então carimbos e assinaturas continuam visíveis.
- **Documentos e dados**: Markdown, TXT, HTML, RTF, EPUB, ODT; Excel, CSV, TSV, JSON, YAML, XML, SQL e tabelas Markdown em qualquer direção.
- **Ferramentas de PDF** (Office → PDF): **Split** em um PDF por página, **Rotate** em todas as páginas a 90 graus (o resto do arquivo não muda), **Images** para extrair as imagens (uma foto sai exatamente como estava, o JPEG guardado no PDF, e um logotipo que aparece em todas as páginas é salvo uma vez só) e **Unlock** para remover as restrições de um PDF que abre livremente mas proíbe imprimir ou copiar. Um PDF que pede senha para abrir continua trancado. Vários PDFs soltos em **PDF** são mesclados com os formulários preenchíveis e os marcadores.
- **Searchable** (Office → PDF): um PDF digitalizado ou a foto de um documento vira um PDF em que você pode pesquisar, selecionar e copiar o texto. As palavras lidas pelo reconhecimento de texto do seu computador são escritas de forma invisível sobre a digitalização, então a página fica exatamente igual *(macOS e Windows)*.
- **Numbers** e **Watermark** (Office → PDF): números de página no rodapé de cada página, ou a palavra que você quiser ("CONFIDENCIAL", "RASCUNHO") como marca-d'água clara e semitransparente em todas as páginas. As duas ficam na posição certa, mesmo numa página girada.
- **Pages** (Office → PDF): as páginas do PDF se abrem num cartão ao lado do círculo. Arraste para reordenar, gire algumas, exclua outras e salve um novo PDF ao lado do original. Cada página continua intacta, com texto, links e campos de formulário.

Se o Microsoft Office ou o LibreOffice estiver instalado, o flipfile usa; senão, o próprio motor dele (baseado no [Typst](https://typst.app) e no PDFium) faz o trabalho. **Nada para instalar em nenhum dos casos.** [Os motores em detalhe (em inglês) ↓](README.md#office-in-detail)

<br clear="right">

<a id="photos"></a>

### Fotos

- **20 formatos** de leitura e gravação: JPG, PNG, WebP, HEIC, AVIF, JPEG XL, TIFF, BMP, GIF, ICO, ICNS, TGA, EXR, HDR, QOI, PPM, SVG; lê PSD, JPEG 2000 e camera RAW.
- **Remove BG** *(macOS 14+)*: o macOS Vision recorta o tema offline num PNG transparente.
- **Comprimir para um tamanho** (1 MB · 500 KB · 200 KB · 100 KB) ou **sem perdas**, **transformações** (girar, espelhar, tons de cinza), **Square 1:1** (adiciona margem: branca em JPG/BMP, transparente nos outros), **GIF animado** a partir de várias fotos, **Slides** a partir de fotos, e **Clean EXIF** (remove GPS e dados da câmera; JPG e PNG sem perder qualidade).
- **Animações continuam animadas**: um GIF, WebP ou PNG animado convertido para GIF, WEBP ou PNG mantém todos os quadros e o tempo deles (um GIF animado em WebP costuma ficar com uma fração do tamanho; o PNG vira APNG).
- **Cores certas**: fotos em Display P3 (iPhone, capturas de tela do Mac) são convertidas para sRGB para ficarem iguais em qualquer lugar.

<a id="photo-editor"></a>

### Photo Editor

Solte uma foto em **Edit** (no anel *Photo*) e ela se abre num cartão ao lado do círculo.

- **Adjust**: brilho, contraste, saturação e temperatura, com trilhas que mostram o efeito de cada um. Clique duas vezes num controle para redefini-lo.
- **Looks**: Vivid, Bright, Warm, Cool, Dramatic, Fade, Mono e Noir, cada um com prévia na sua foto. Um look ajusta os controles, então dá para refinar depois.
- **Crop & Rotate**: arraste os cantos ou trave uma proporção (Square, 4:5, 3:4, 2:3, 9:16, 4:3, 3:2, 16:9, a original). O recorte acompanha quando você gira e espelha.
- **Resize**: uma largura ou altura exata, 75 / 50 / 25 %, ou um lado maior (3840 · 2560 · 1920 · 1280 · 1080 px). A foto na tela diminui com o novo tamanho, e ela nunca é ampliada.
- **Undo / redo** (<kbd>⌘ Z</kbd> / <kbd>⇧ ⌘ Z</kbd>, no Windows e no Linux <kbd>Ctrl Z</kbd> / <kbd>Ctrl Y</kbd>), segure <kbd>\\</kbd> ou **Hold to compare** para ver o antes, e **Cancel** pergunta antes de descartar suas edições.
- **Save** grava `photo_edited.jpg` ao lado do original, em resolução total e no próprio formato (HEIC, PNG com transparência, WebP e assim por diante; camera RAW e PSD em JPG). O círculo mostra **Saved**; clique para ver o arquivo. <kbd>⌘ S</kbd> / <kbd>Ctrl S</kbd> salva e deixa você continuar editando.
- **S · M · L** e a alça do canto redimensionam o editor, que lembra o tamanho.

A prévia é calculada exatamente como a foto salva: o que você vê é o que você recebe.

<a id="video--audio"></a>

### Vídeo e áudio

- **Vídeo**: MP4, MOV, WEBM, MKV, AVI, FLV, **clipes GIF**; **Mute**, **extrair áudio**, **1080p / 720p**, **Compress** e **Subtitles**.
- **Áudio**: MP3, WAV, M4A (AAC), FLAC, OGG, AIFF, OPUS, AAC, CAF, ALAC, WMA. Solte um vídeo em qualquer formato de áudio para tirar a trilha sonora.
- **Nativo onde o seu sistema permite**: com o `ffmpeg` instalado, ele é usado (todos os formatos e ferramentas). Sem ele, o macOS faz sozinho WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF, MP4, MOV, além de Mute, 1080p, 720p e Compress; o Windows faz MP4, Mute, 1080p, 720p e Compress. O resto das conversões de áudio no Windows, e vídeo e áudio no Linux, precisam do `ffmpeg`.

<a id="archives"></a>

### Arquivos compactados

Solte arquivos ou pastas inteiras em **Files** no saguão.

- **Juntar**: **ZIP**, **7Z**, **TAR.GZ**, e dentro de **More** TAR, TAR.XZ, TAR.ZST e TAR.BZ2. Tudo o que você soltar vai para um único arquivo compactado ao lado: `Photos.zip` para uma pasta, `report.zip` para um arquivo, `Archive.zip` para vários. Pastas, datas de modificação, permissões e links são mantidos; `.DS_Store` e `Thumbs.db` ficam de fora. O ZIP comprime cada arquivo no próprio núcleo e guarda como estão os arquivos já comprimidos, como fotos e vídeos; o 7Z usa LZMA2 em todos os núcleos.
- **Extrair**: ZIP (incluindo Deflate64, BZip2, LZMA, XZ e Zstandard), 7Z, TAR, TAR.GZ, TAR.XZ, TAR.ZST, TAR.BZ2, TAR.LZ e `.gz`, `.xz`, `.zst` e `.bz2` avulsos são lidos pelo próprio flipfile; RAR, ISO, CAB, XAR, CPIO e DEB abrem com o extrator nativo do seu sistema (macOS, e Windows 11 para RAR). Um arquivo compactado com um único arquivo ou pasta entrega esse item como está; senão, o conteúdo vai para uma pasta com o nome do arquivo compactado.
- **Converter**: solte um arquivo compactado em outro formato para trocar, com o mesmo conteúdo (`photos.rar` → `photos.zip`).
- **Senha**: **ZIP · password** (anel Files) e **7Z · password** (dentro de More) criptografam o que você soltar com AES-256, e o 7Z também esconde os nomes dos arquivos. O flipfile pede a senha duas vezes e nunca a guarda. Um arquivo compactado solto ali vira uma cópia criptografada (`photos_locked.zip`). **Extract** pede a senha de um ZIP ou 7Z criptografado e pergunta de novo se estiver errada. Quem receber abre um ZIP AES com flipfile, 7-Zip, WinRAR ou Keka; o extrator nativo do macOS e de Windows mais antigos só lê a criptografia antiga ZipCrypto.
- **Seguro com qualquer download**: ele nunca grava fora da pasta de extração (nada de "zip slip"), descarta links que apontam para fora, interrompe um arquivo compactado que encheria o seu disco e não deixa nada pela metade se falhar. Um arquivo protegido por senha é informado como tal.

<a id="fonts"></a>

### Fontes

**Files → Fonts** transforma uma fonte de desktop numa fonte para web e vice-versa: **WOFF2** (a menor, para sites), **WOFF**, ou **TTF/OTF** para instalar. Os contornos TrueType são reescritos do jeito nativo do WOFF2 (a mesma transformação do codificador do Google), então um TTF de 400 KB costuma ficar com uns 140 KB. Todas as tabelas voltam sem mudanças, então hinting, kerning, eixos variáveis e glifos coloridos ficam intactos. O formato de desktop depende dos contornos da fonte: `.ttf` para TrueType, `.otf` para PostScript (CFF). Coleções de fontes (`.ttc`) não são convertidas.

<a id="make-it-yours"></a>

### Do seu jeito

- **Ring Workshop** (<kbd>⌘ ,</kbd> / <kbd>Ctrl ,</kbd>): reorganize qualquer anel ou troque para um **Direct Ring** simples de 3 a 10 espaços que abre na hora. Perfis prontos (*Designer & Web*, *Developer & Data*, *Office & Docs*, *Creator & Media*) e os seus.
- **Cole** imagens ou arquivos copiados com <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd>. **Mostre ou esconda** o flipfile de qualquer lugar com <kbd>⌘ ⇧ K</kbd> / <kbd>Ctrl ⇧ K</kbd>.
- **Barra de menus / bandeja**: **Keep on Top** (mantém o círculo acima das outras janelas), **Show in Dock** (macOS), conversões recentes, **Undo** (os resultados vão para a lixeira, então dá para recuperar) e tamanho e qualidade padrão.
- **Atualizações com um clique**, assinadas e verificadas, de dentro do app.
- **Vidro nativo**: Liquid Glass transparente no macOS 26, com temas de cor para o Ring Workshop; no Windows e no Linux, um círculo quase opaco, para que os rótulos continuem legíveis sobre qualquer janela.

<br>

<a id="download"></a>

## Baixar

Pegue a versão mais recente em **[Releases](https://github.com/wcksnrdn/flipfile/releases/latest)** (cerca de 600 MB, até 700 MB no Linux: os modelos de IA para ampliação, colorização e transcrição são a maior parte).

| Seu computador | Instale com |
|---|---|
| **macOS** (Apple Silicon e Intel) | `brew install wcksnrdn/tap/flipfile` |
| **Windows** 10 / 11 | `winget install wcksnrdn.flipfile` · ou `flipfile_x.y.z_x64-setup.exe` |
| Mac com Apple Silicon (M1–M4) | `flipfile_x.y.z_aarch64.dmg` |
| Mac com Intel | `flipfile_x.y.z_x64.dmg` |
| **Linux** | Debian/Ubuntu `.deb` · Fedora `.rpm` · qualquer distribuição `.AppImage` |

Ou instale com uma linha:

```bash
# macOS & Linux
curl -fsSL https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.sh | sh
```

```powershell
# Windows 10 / 11 (PowerShell)
irm https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.ps1 | iex
```

<details>
<summary><b>Primeira abertura: se aparecer "can't be verified" ou "Windows protected your PC"</b></summary>

O flipfile ainda não é notarizado pela Apple nem assinado para Windows (isso exige certificados pagos), então a primeira abertura pede um clique a mais:

- **macOS**: abra o flipfile, clique em **Done** e depois em **Open Anyway** em **System Settings → Privacy & Security**. Só uma vez.
- **Windows**: clique em **More info → Run anyway**.
- **Linux**: `sudo apt install ./flipfile_*.deb`, `sudo dnf install ./flipfile-*.rpm`, ou `chmod +x` no AppImage e execute.

</details>

<details>
<summary><b>Verifique o seu download</b></summary>

Os avisos acima significam que ainda não há um certificado pago, não que algo foi detectado. Você mesmo pode conferir o arquivo:

- **Procedência do build**: cada instalador é compilado pelo GitHub Actions a partir do commit marcado e vem com um atestado assinado. `gh attestation verify flipfile_x.y.z_aarch64.dmg --repo wcksnrdn/flipfile` mostra o workflow e o commit que o geraram, e falha se o arquivo tiver sido alterado.
- **Checksums**: compare com o `SHA256SUMS.txt` da página da versão usando `shasum -a 256 -c SHA256SUMS.txt --ignore-missing` (Windows: `certutil -hashfile <file> SHA256`).
- **Teste offline**: desligue o Wi-Fi; todos os recursos continuam funcionando.

Mais detalhes em [SECURITY.md](SECURITY.md#verify-your-download) (em inglês).

</details>

<br>

<a id="how-to-use"></a>

## Como usar

1. **Arraste** um arquivo até o círculo de vidro. O **saguão** se abre ao redor: **Photo · Office · Video · Music · Files** (mais **AI ✦** num Mac com Apple Intelligence).
2. **Aponte** para uma sala para entrar e depois para um formato ou ferramenta. A fatia **Back ‹** fica de onde você veio, então voltar é só um movimento pequeno.
3. **Solte.** O resultado aparece ao lado do original. Clique no círculo para abri-lo.

Segure <kbd>⌥ Option</kbd> / <kbd>Alt</kbd> enquanto arrasta para ver, no lugar, os **níveis de compressão** e as predefinições de tamanho.

<details>
<summary><b>Todos os anéis e fatias</b></summary>

| Anel | Fatias |
|---|---|
| **Saguão** | **Photo** · **Office** · **Video** · **Music** · **Files** · **AI ✦** *(resumo, macOS)* |
| **Photo** | JPG · PNG · WEBP · HEIC · PDF · **Edit** *(Photo Editor)* · **Formats •••** · **Tools ✦** · Back ‹ |
| **Photo → Formats** | AVIF · TIFF · GIF · BMP · ICO *(múltiplo)* · ICNS *(macOS)* · **Pro / 3D •••** · Back ‹ |
| **Photo → Formats → Pro / 3D** | JPEG · TGA *(jogos)* · EXR *(32f HDR)* · HDR *(RGBE)* · QOI *(rápido)* · JXL *(sem perdas)* · PPM *(netpbm)* · SVG *(incorporado)* · Back ‹ |
| **Photo → Tools** | **Compress** *(para um tamanho)* · **Remove BG** *(macOS)* · **Upscale** *(Photo · Text · Plain, 2× / 4×)* · **Colorize** *(preto e branco)* · **Transform** · **Square 1:1** · **GIF anim** · **Slides** *(pptx)* · **Clean EXIF** · Back ‹ |
| **Photo → Tools → Compress** | Auto · 1 MB max · 500 KB max · 200 KB max · 100 KB max · Lossless · Back ‹ |
| **Photo → Tools → Transform** | Rotate 90° › · Rotate ‹ 90° · Rotate 180° · Flip horiz · Flip vert · B&W gray · Back ‹ |
| **Office** | PDF · WORD *(docx)* · **WORD OCR** · EXCEL *(xlsx)* · **SLIDES** *(pptx)* · CSV · **Docs •••** · **Data •••** · **PDF Tools ✦** · Back ‹ |
| **Office → Docs** | MD · TXT · HTML · RTF · EPUB · ODT · Back ‹ |
| **Office → Data** | JSON · TSV · YAML · XML · SQL *(insert)* · MD *(tabela)* · Back ‹ |
| **Office → PDF Tools** | Split *(páginas)* · Rotate *(90° ›)* · Images *(extrair)* · Unlock *(restrições)* · Searchable *(OCR)* · Numbers · Watermark · Pages *(reordenar)* · Back ‹ |
| **Video** | MP4 · MOV · WEBM · MKV · AVI · **GIF** *(clipe)* · **Tools ✦** · Back ‹ |
| **Video → Tools** | **Compress** · **Mute** · **Audio** *(extrair)* · **1080p** · **720p** · FLV · **Subtitles ✦** · Back ‹ |
| **Music** | MP3 · WAV · M4A *(AAC)* · FLAC · OGG · **More •••** · **Transcribe ✦** · Back ‹ |
| **Music → More** | AIFF · OPUS · AAC · CAF · ALAC *(sem perdas)* · WMA · Back ‹ |
| **Transcribe** / **Subtitles** | SRT *(legendas)* · VTT *(legendas web)* · LRC *(letras)* · ASS *(com estilo)* · TXT *(transcrição)* · WORD *(transcrição)* · MD *(notas)* · Back ‹ |
| **Files** | ZIP · 7Z *(o menor)* · TAR.GZ · **Extract** *(descompactar)* · ZIP *(senha)* · **More •••** · **Fonts** · Back ‹ |
| **Files → More** | TAR *(sem compressão)* · TAR.XZ *(pequeno)* · TAR.ZST *(rápido)* · TAR.BZ2 · 7Z *(senha)* · Back ‹ |
| **Files → Fonts** | TTF/OTF *(desktop)* · WOFF *(web)* · WOFF2 *(web, menor)* · Back ‹ |
| **Anel ⌥ / Alt** | **Light** · **Balanced** · **Strong** · **Extreme** · 50% · 1080p · 720p · Original |

Os anéis só mudam quando você *entra* numa fatia, então nunca ficam indo e voltando quando a sua mão para.

</details>

<details>
<summary><b>Atalhos de teclado</b></summary>

| Atalho | Ação |
|---|---|
| <kbd>⌘ ⇧ K</kbd> / <kbd>Ctrl ⇧ K</kbd> | Mostrar / esconder o flipfile de qualquer lugar |
| <kbd>⌘ ,</kbd> / <kbd>Ctrl ,</kbd> | Abrir / fechar o Ring Workshop |
| <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd> | Colar uma imagem ou arquivos copiados |
| <kbd>⌥ Option</kbd> / <kbd>Alt</kbd> *(segurado enquanto arrasta)* | Níveis de compressão com tamanhos, predefinições de tamanho |
| <kbd>Esc</kbd> | Cancelar uma colagem, fechar o Ring Workshop, cancelar o Photo Editor |
| <kbd>⌘ Q</kbd> / <kbd>Ctrl Q</kbd> | Sair |

</details>

<details>
<summary><b>Colar, resultados, bandeja e tamanho padrão</b></summary>

**Colar**: clique no círculo, pressione <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd>, aponte para um formato e **clique**. Uma imagem copiada é salva em **Downloads** como `Clipboard 2026-10-20 at 14.03.12.png`; arquivos copiados são convertidos ao lado dos originais, como se você os tivesse soltado. <kbd>Esc</kbd> ou um clique no centro cancela.

**Depois de uma conversão**: clique no círculo nos segundos seguintes para ver o resultado. Segure e arraste para colocar o círculo onde quiser. Um balão ao lado do círculo explica qualquer falha, arquivo por arquivo, e o que uma compressão ganhou e perdeu.

**Barra de menus / bandeja**

| Item | O que faz |
|---|---|
| Show / Hide flipfile | Traz a janela para a frente ou esconde |
| Keep on Top | Mantém o círculo acima das outras janelas |
| Show in Dock | *(macOS)* Desmarcado, o flipfile fica só na barra de menus, fora do Dock e do Cmd+Tab |
| Ring Workshop… | Personalize os anéis, os perfis de espaço de trabalho e, no macOS, o Ring Look |
| Recent Conversions | Seus 10 últimos resultados; clique para ver um. *Clear History* limpa a lista |
| Undo Last Conversion | Manda o último resultado para a **lixeira**, então ainda dá para recuperar |
| Resize, Quality | O padrão de toda conversão (abaixo) |
| Check for Updates… | Procura uma nova versão agora |
| Quit flipfile | Fecha o app |

No macOS, o ícone se adapta a barras de menus claras e escuras. No Windows, o clique esquerdo mostra ou esconde e o direito abre o menu. No Linux, o menu é a única entrada.

**Tamanho e qualidade padrão de toda conversão** (menu da bandeja):

| Resize | Quality *(JPG, AVIF, PDF)* |
|---|---|
| Original Size *(padrão)* | Best (95%) |
| 50% | High (90%) *(padrão)* |
| Max 3840 px (4K) | Balanced (80%) |
| Max 1920 px (Full HD) | Smaller File (65%) |
| Max 1280 px (HD) | |
| Max 800 px | |

Quando você muda, o círculo mostra um pequeno selo como `1080p · 80%`. As imagens nunca são ampliadas. Solte direto numa **predefinição de tamanho** do anel ⌥ / Alt para redimensionar uma foto no próprio formato, ou aponte para uma predefinição, solte a tecla e solte o arquivo num formato para redimensionar *e* converter de uma vez.

</details>

<br>

<a id="supported-formats"></a>

## Formatos compatíveis

Mais de **150 formatos, ferramentas e conversões**, todos no seu computador.

<details open>
<summary><b>📸 Fotos e imagens</b></summary>

| Formato | Extensões | Leitura | Gravação | Observações |
|---|---|:---:|:---:|---|
| **JPEG / JPG** | `.jpg`, `.jpeg` | ✓ | ✓ | Cor em resolução total em High/Best; ajustado por MS-SSIM nas qualidades focadas em tamanho |
| **PNG** | `.png` | ✓ | ✓ | Sem perdas; otimizado com `oxipng` multinúcleo por Compress e Lossless |
| **WebP** | `.webp` | ✓ | ✓ | Com perdas (segue o Quality, ajustado para capturas de tela) ou sem perdas |
| **HEIC / HEIF** | `.heic`, `.heif` | ✓ | ✓ *(macOS)* | Display P3 / sRGB; codificação por hardware no macOS |
| **AVIF** | `.avif` | ✓ | ✓ | Compressão AV1; codificador do macOS, rav1e nos outros |
| **TIFF** | `.tiff`, `.tif` | ✓ | ✓ | Compressão Deflate sem perdas com Compress |
| **BMP** | `.bmp` | ✓ | ✓ | 24 bits sem alfa |
| **GIF** | `.gif` | ✓ | ✓ | Um quadro; várias fotos → GIF animado |
| **Windows ICO** | `.ico` | ✓ | ✓ | 16 a 256 px num ícone |
| **Apple ICNS** | `.icns` | — | ✓ | Tamanhos Retina de 16 a 1024 px |
| **SVG** | `.svg` | — | ✓ | Um SVG que envolve dados PNG sem perdas |
| **TGA** | `.tga` | ✓ | ✓ | Texturas de jogos e VFX, 24/32 bits |
| **OpenEXR** | `.exr` | ✓ | ✓ | HDR de ponto flutuante de 32 bits |
| **Radiance HDR** | `.hdr` | ✓ | ✓ | HDR RGBE |
| **QOI** | `.qoi` | ✓ | ✓ | Sem perdas, rápido |
| **JPEG XL** | `.jxl` | ✓ | ✓ | Lê com e sem perdas em todos os sistemas; grava sem perdas |
| **Netpbm PPM** | `.ppm` | ✓ | ✓ | Portable Pixmap |
| **Photoshop PSD** | `.psd` | ✓ *(codec do sistema)* | — | Imagem achatada |
| **JPEG 2000** | `.jp2`, `.j2k` | ✓ *(codec do sistema)* | — | |
| **Camera RAW** | `.dng`, `.cr2`, `.cr3`, `.nef`, `.arw`, `.orf`, `.rw2`, `.raf` | ✓ *(codec do sistema)* | — | Canon, Nikon, Sony, Apple, Fuji, Olympus, Panasonic |

</details>

<details>
<summary><b>✨ Ferramentas de foto</b></summary>

| Ferramenta | Fatia | O que faz |
|---|---|---|
| **Níveis de compressão** | Anel ⌥ / Alt | Light · Balanced · Strong · Extreme, com o tamanho antes de soltar |
| **Comprimir para um tamanho** | `1 MB` · `500 KB` · `200 KB` · `100 KB` | Garantido abaixo do tamanho; baixa a qualidade e depois a resolução, se preciso |
| **Lossless / Auto** | `Lossless` · `Auto` | Nem um pixel alterado com `oxipng` / WebP sem perdas / Deflate, ou menor automaticamente |
| **AI Upscale** | `Upscale ›` `Photo` · `Text` · `Plain` (2× / 4×) | Photo: texturas e rostos, suas cores um pouco mais vivas. Text: lê o texto e o redigita nítido. Plain: só maior. Mesmo formato, até 200 MP |
| **AI Colorize** | `Colorize` | Colore uma foto em preto e branco ou sépia (DDColor), mesmo tamanho e formato |
| **Remover fundo** | `Remove BG` *(macOS 14+)* | O tema num PNG transparente, com o macOS Vision |
| **Transformações** | `Rotate` · `Flip` · `B&W` | Girar 90°/180°, espelhar, tons de cinza, no formato do arquivo |
| **Square 1:1** | `Square 1:1` | Adiciona margem para formar um quadrado sem recortar (branca em JPG/BMP, transparente nos outros) |
| **GIF animado** | `GIF anim` | Várias fotos → um GIF em loop |
| **Slides** | `Slides` | Uma foto → um slide 16:9; várias → uma apresentação |
| **Remover metadados** | `Clean EXIF` | Remove EXIF, GPS, XMP, IPTC e comentários; JPG e PNG sem perder qualidade, perfil de cor mantido |

</details>

<details>
<summary><b>📄 Documentos e Office</b></summary>

| Formato | Extensões | Leitura | Gravação | Observações |
|---|---|:---:|:---:|---|
| **PDF** | `.pdf` | ✓ | ✓ | Typst e PDFium embutidos; → Word editável, slides, imagens (200 dpi); vários PDFs e fotos → um PDF mesclado |
| **Word** | `.docx` | ✓ | ✓ | Layout, tabelas, estilos, imagens; → PDF, PPTX, MD, TXT, HTML, RTF, EPUB, ODT |
| **WORD OCR** | digitalizações e fotos → `.docx` | ✓ | ✓ | macOS Vision / OCR do Windows; mantém a digitalização atrás |
| **Word antigo** | `.doc`, `.dot` | ✓ | — | Quando o Word ou o LibreOffice está instalado |
| **PowerPoint** | `.pptx`, `.ppsx`, `.pptm`, `.potx` | ✓ | ✓ | → PDF, imagens, folheto do Word, tópicos; qualquer coisa → slides |
| **PowerPoint antigo** | `.ppt`, `.pps`, `.pot`, `.odp` | ✓ | — | Pelo PowerPoint ou LibreOffice (tópicos de `.odp` embutidos) |
| **Markdown / TXT / HTML / RTF / EPUB / ODT** | `.md`, `.txt`, `.html`, `.rtf`, `.epub`, `.odt` | ✓ | ✓ | Em qualquer direção, mais → Word, PDF, slides |
| **AI Summary** *(macOS)* | qualquer documento, digitalização ou gravação | ✓ | `.md` | Apple Intelligence, neste Mac |

</details>

<details>
<summary><b>📊 Planilhas e dados</b></summary>

| Formato | Extensões | Leitura | Gravação | Observações |
|---|---|:---:|:---:|---|
| **Excel** | `.xlsx`, `.xlsm` | ✓ | ✓ | Cada planilha impressa em PDF com os formatos numéricos do Excel |
| **Excel antigo e Calc** | `.xls`, `.xlt`, `.ods` | ✓ | — | Pelo Excel ou LibreOffice |
| **CSV / TSV** | `.csv`, `.tsv`, `.tab` | ✓ | ✓ | Separador detectado automaticamente; mantém zeros à esquerda |
| **JSON / YAML / XML** | `.json`, `.yaml`, `.yml`, `.xml` | ✓ | ✓ | Registros ⇄ tabela |
| **SQL** | `.sql` | — | ✓ | `CREATE TABLE` + `INSERT INTO` a partir de qualquer tabela |
| **Tabela Markdown** | `.md` | ✓ | ✓ | Estilo GitHub |

</details>

<details>
<summary><b>🎬 Vídeo, 🎵 áudio e 🎙️ fala</b></summary>

| Formato / ferramenta | Leitura | Gravação | Observações |
|---|:---:|:---:|---|
| **MP4** (H.264 + AAC), **MOV**, **WEBM** (VP9 + Opus), **MKV**, **AVI**, **FLV** | ✓ | ✓ | |
| **Clipe GIF** | ✓ | ✓ | 12 fps, reduzido com Lanczos |
| **Compress** (níveis ou Video → Tools), **Mute**, **extrair áudio**, **1080p**, **720p** | ✓ | ✓ | Mute e Compress nativos no macOS e no Windows |
| **MP3**, **WAV**, **M4A (AAC)**, **FLAC**, **OGG**, **AIFF**, **OPUS**, **AAC**, **CAF**, **ALAC**, **WMA** | ✓ | ✓ | Solte um vídeo para extrair o áudio |
| **Legendas / transcrição** | gravações e vídeos | SRT · VTT · ASS · LRC · SBV · TXT · DOCX · MD | Whisper `small`, 99 idiomas |
| **Arquivos de legenda** | SRT · VTT · ASS/SSA · LRC · SBV | SRT · VTT · ASS · LRC · SBV · TXT · DOCX · MD | Convertidos, não transcritos |

*Com o `ffmpeg` instalado, ele é usado (todos os formatos e ferramentas). Sem ele: o macOS faz WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF, MP4, MOV, Mute, 1080p, 720p e Compress, e o Windows faz MP4, Mute, 1080p, 720p e Compress. O Linux precisa do `ffmpeg` para vídeo e áudio. Legendas e transcrições leem o áudio por conta própria em qualquer sistema.*

</details>

<details>
<summary><b>🗂️ Arquivos compactados</b></summary>

| Formato | Extensões | Leitura | Gravação | Observações |
|---|---|:---:|:---:|---|
| **ZIP** | `.zip`, `.zipx` | ✓ | ✓ | Deflate em todos os núcleos; lê Deflate64, BZip2, LZMA, XZ, Zstandard, PPMd |
| **7-Zip** | `.7z` | ✓ | ✓ | LZMA2, sólido, todos os núcleos; lê LZMA, BZip2, Deflate, PPMd, Zstandard |
| **TAR** | `.tar` | ✓ | ✓ | GNU e POSIX, nomes longos, links |
| **TAR.GZ / .XZ / .ZST / .BZ2 / .LZ** | `.tar.gz`, `.tgz`, `.tar.xz`, `.txz`, `.tar.zst`, `.tar.bz2`, `.tar.lz` | ✓ | ✓ *(exceto LZ)* | XZ e Zstandard em todos os núcleos |
| **Arquivos comprimidos avulsos** | `.gz`, `.xz`, `.zst`, `.bz2`, `.lz` | ✓ | — | `server.log.gz` → `server.log` |
| **RAR, ISO, CAB, XAR, CPIO, DEB, .Z** | `.rar`, `.iso`, `.cab`, … | ✓ | — | Pelo extrator do seu sistema (bsdtar); RAR no macOS e no Windows 11 |
| **Fontes** | `.ttf`, `.otf`, `.woff`, `.woff2` | ✓ | ✓ | WOFF2 com transformação glyf, tabelas intactas |

</details>

<details>
<summary><b>Onde ficam os resultados</b></summary>

O flipfile **nunca sobrescreve** um arquivo; se o nome já existir, ele acrescenta `_2`, `_3`…

| Ação | Resultado |
|---|---|
| Converter `photo.png` para JPG | `photo_converted.jpg` ao lado do original |
| Várias imagens ou PDFs → PDF / várias imagens → PowerPoint | `firstfile_merged.pdf` / `firstimage_merged.pptx` |
| Word / Excel / PowerPoint → PDF | `report_converted.pdf` |
| PDF → Word | `report_converted.docx` |
| PDF ou Word com várias páginas → PNG | uma pasta `document_pages/` com `page-01.png` … |
| Nível de compressão, para um tamanho, sem perdas | `photo_compressed.jpg` · `photo_200kb.jpg` · `photo_lossless.png` |
| AI upscale | `photo_2x.jpg` / `photo_4x.jpg` |
| Remover fundo / remover metadados | `photo_nobg.png` / `photo_clean.jpg` |
| Girar / espelhar / tons de cinza / quadrado | `photo_rotated.jpg` · `photo_flipped.jpg` · `photo_grayscale.jpg` · `photo_square.jpg` |
| Várias imagens → GIF animado | `firstimage_animated.gif` |
| Vídeo → GIF / Mute / 1080p | `clip_animated.gif` · `clip_muted.mp4` · `clip_1080p.mp4` |
| Transcribe → SRT / VTT / TXT / Word / MD | `clip.srt` · `clip.vtt` · `clip_transcript.txt` · `clip_transcript.docx` · `clip_transcript.md` |
| AI Summary | `report_summary.md` |
| Files → ZIP / 7Z / TAR.GZ | `Photos.zip` (uma pasta) · `report.zip` (um arquivo) · `Archive.zip` (vários) |
| Extract | o arquivo ou pasta de dentro, ou uma pasta com o nome do arquivo compactado |
| PDF → Split / Rotate / Images / Unlock | pasta `report_pages/` · `report_rotated.pdf` · pasta `report_images/` · `report_unlocked.pdf` |
| Fonte → WOFF2 / WOFF / TTF | `Brand.woff2` · `Brand.woff` · `Brand.ttf`, mesmo nome, ao lado |
| Arquivo de legenda → outro | `film.vtt` · `film.ass` · `film.lrc` · `film_transcript.txt` |
| Imagem colada da área de transferência | `~/Downloads/Clipboard 2026-10-20 at 14.03.12.png` |

</details>

<details>
<summary><b>Observações por sistema</b></summary>

| | macOS | Windows | Linux |
|---|---|---|---|
| Leitura de HEIC / AVIF | Nativa (ImageIO) | **HEIF Image Extensions** grátis da Microsoft Store (mais **AV1 Video Extension** para AVIF); o flipfile avisa se faltar alguma | Não compatível |
| Gravação de HEIC | ✓ | — | — |
| Anel de compressão ⌥ / Alt | ✓ | ✓ | Predefinições no menu da bandeja |
| Vídeo sem `ffmpeg` | MP4, MOV, Mute, 1080p, 720p, Compress | MP4, Mute, 1080p, 720p, Compress | Precisa do `ffmpeg` |
| Áudio sem `ffmpeg` | WAV, M4A, AAC, ALAC, FLAC, AIFF, CAF | Só níveis de compressão | Precisa do `ffmpeg` |
| Remove BG | macOS 14+ | — | — |
| WORD OCR | Vision | Windows.Media.Ocr | — |
| AI Summary | macOS 26 + Apple Intelligence | — | — |
| AI Upscale | Neural Engine + GPU | GPU DirectX 12 (DirectML) | CPU |
| Texto redigitado no Upscale Text | Vision OCR | Windows.Media.Ocr | — (ampliado com fidelidade) |
| Transcribe | GPU no Apple Silicon | CPU | CPU (AVX2) |
| Efeito de vidro | Liquid Glass nativo (macOS 26+), desfoque antes | Quase opaco (CSS) | Quase opaco (CSS) |

</details>

<br>

<a id="privacy--security"></a>

## Privacidade e segurança

O flipfile funciona **offline**. Seus arquivos nunca saem do seu computador: sem conta, sem telemetria. A única chamada de rede automática é a verificação de atualizações, que lê `latest.json` nos GitHub Releases deste repositório e não envia nada sobre você nem sobre seus arquivos; uma atualização só é instalada se tiver a assinatura do mantenedor. Fora isso, só o modelo de tradução do Translate é baixado do Hugging Face, se você pedir no Ring Workshop. Os resumos de IA são escritos pelo modelo **no dispositivo** da Apple Intelligence, e a transcrição e a ampliação rodam com modelos embutidos, então nada é enviado aí também.

<details>
<summary><b>O que fica salvo, em detalhe</b></summary>

Dois arquivos pequenos na pasta de dados do app:

| Arquivo | Conteúdo |
|---|---|
| `history.json` | Os caminhos das suas 50 últimas conversões (para *Recent Conversions* e *Undo*) |
| `settings.json` | Suas escolhas de Resize e Quality, Keep on Top e Show in Dock |

| Sistema | Pasta de dados do app |
|---|---|
| macOS | `~/Library/Application Support/com.satria.flipfile/` |
| Windows | `%APPDATA%\com.satria.flipfile\` |
| Linux | `~/.local/share/com.satria.flipfile/` |

O layout do Ring Workshop, os perfis de espaço de trabalho e o Ring Look ficam salvos no armazenamento da própria janela do app (`localStorage`) no seu computador. Imagens coladas da área de transferência vão primeiro para a pasta de cache do app; essa cópia é substituída na próxima colagem e apagada a cada inicialização. *Clear History* no menu da bandeja esvazia o `history.json`. Um arquivo arrastado por cima da janela pode ser lido para estimar o tamanho comprimido, mas não é convertido nem nada é gravado ao lado dele até você soltá-lo.

</details>

<details>
<summary><b>Segurança, camada por camada</b></summary>

O flipfile abre arquivos de qualquer lugar, então foi feito para continuar seguro mesmo que uma camada falhe.

| Camada | Proteção |
|---|---|
| **Content Security Policy** (`tauri.conf.json`) | A interface só pode executar os arquivos de scripts, estilos e fontes do próprio app. Sem `eval`, sem scripts ou manipuladores de eventos inline, sem imagens, frames ou chamadas de rede externas. `default-src 'none'`. |
| **CSP do servidor de dev** (`vite.config.ts`) | O `tauri dev` recebe a mesma política do servidor de dev do Vite (exceto os scripts e estilos inline de que o hot reload precisa). |
| **Protótipos congelados** | O `freezePrototype` bloqueia ataques de poluição de protótipo no webview. |
| **Capacidades mínimas** (`capabilities/`) | A interface só pode ouvir eventos, ler o fator de zoom, mover a própria janela, mostrar um arquivo e chamar os comandos do flipfile. O painel de resumo e o balão de notificação só podem fazer o próprio trabalho. Todo o resto é negado. |
| **Os comandos do app também sob ACL** (`build.rs`) | Os comandos do flipfile são declarados num `AppManifest`, então as capacidades valem para eles como para os comandos de plugins. |
| **Só os arquivos que você autorizou** (`src-tauri/src/state/grants.rs`) | O backend só converte arquivos que você realmente soltou ou colou, registrados a partir do evento nativo antes que a interface os receba. A pasta de saída é escolhida em Rust, não pela interface. |
| **Entradas verificadas** | Nomes de imagens coladas são sanitizados; valores de posição e tamanho da janela são conferidos. |
| **Decodificação com segurança de memória** | As imagens são decodificadas em Rust; HEIC/AVIF pelo sistema; PDFs pelo PDFium, fixado numa versão conhecida. |
| **Downloads fixados** (`scripts/fetch-*.mjs`) | PDFium, os modelos de IA e o ONNX Runtime são fixados por SHA-256 e conferidos de novo a cada build; uma diferença interrompe o build. |
| **Apps do Office executados com segurança** (`src-tauri/src/office/apps.rs`) | Os caminhos são passados como argumentos, nunca inseridos no texto de um script. Cada execução tem limite de tempo, e o LibreOffice usa um perfil temporário próprio. Documentos Word são lidos com limites de tamanho (contra bombas zip), links externos nunca são seguidos, e o texto é escapado antes da diagramação. |
| **IA num processo separado** (`src-tauri/intelligence/main.swift`) | A Apple Intelligence roda num pequeno auxiliar, `flipfile-ai`, que só recebe o texto do documento. Se o modelo travar ou falhar, o app não cai junto. |
| **Offline** | Sem telemetria, sem conteúdo externo; o webview só pode falar com o próprio app. |

Baixe o flipfile **somente pelos GitHub Releases deste repositório** (ou pelo tap do Homebrew e pelo Winget, que apontam para eles). Informe vulnerabilidades como descrito no [SECURITY.md](SECURITY.md), não numa issue pública.

</details>

<br>

<a id="faq"></a>

## Perguntas frequentes

<details>
<summary><b>O flipfile é grátis mesmo?</b></summary>

Sim. Código aberto sob a licença MIT: sem período de teste, sem versão Pro, sem marca-d'água, sem conta.

</details>

<details>
<summary><b>Meus arquivos são enviados para algum lugar?</b></summary>

Não. Conversão, compressão, ampliação, transcrição e resumos acontecem todos no seu computador. Desligue o Wi-Fi e tudo continua funcionando. A única chamada de rede automática é a verificação de atualizações no GitHub Releases. Um modelo de tradução só é baixado do Hugging Face se você pedir no Ring Workshop.

</details>

<details>
<summary><b>Por que o download tem cerca de 600 MB?</b></summary>

Ele traz os modelos de IA, para que nada precise ser baixado depois nem enviado a um servidor: Whisper para transcrição (cerca de 190 MB), ampliação e restauração de rostos (cerca de 140 MB), e Upscale Photo, Upscale Text (com as open fonts que ele usa para redigitar) e Colorize (cerca de 300 MB). Também traz o PDFium e o Typst, o motor de diagramação dos documentos do Office. No Windows e no Linux, inclui ainda o ONNX Runtime.

</details>

<details>
<summary><b>Preciso do Microsoft Office, LibreOffice ou ffmpeg?</b></summary>

Para documentos, não: o flipfile tem o próprio motor para Word, Excel e PowerPoint (os antigos `.doc`/`.xls`/`.ppt` precisam do Office ou do LibreOffice). Para vídeo e áudio, depende do sistema: o macOS faz os formatos comuns sozinho, o Windows faz MP4, Mute, 1080p, 720p e Compress, e o Linux precisa do `ffmpeg` (`sudo apt install ffmpeg`). Instalar o `ffmpeg` libera todos os formatos e ferramentas em qualquer sistema. O Transcribe não precisa do `ffmpeg` para os formatos comuns.

</details>

<details>
<summary><b>Por que meu Mac ou PC mostra um aviso na primeira abertura?</b></summary>

O flipfile ainda não é assinado com um Apple Developer ID nem com um certificado de assinatura de código do Windows pagos, então o Gatekeeper e o SmartScreen não reconhecem o publicador. Isso não significa que algo foi detectado. Veja [Primeira abertura](#download) para o clique único e [Verifique o seu download](#download) para conferir o arquivo você mesmo.

</details>

<details>
<summary><b>Quais recursos exigem um Mac?</b></summary>

O AI Summary exige um Mac com Apple Intelligence (macOS 26, Apple Silicon), o Remove BG exige macOS 14+, e gravar HEIC é exclusivo do macOS. O WORD OCR funciona no macOS e no Windows. Todo o resto também funciona no Windows, incluindo Transcribe, AI Upscale e os níveis de compressão. No Linux, documentos, fotos, Transcribe e AI Upscale funcionam direto; vídeo e áudio precisam do `ffmpeg`, e o anel ⌥ / Alt ainda não existe lá (use Resize / Quality no menu da bandeja).

</details>

<details>
<summary><b>Como atualizo?</b></summary>

O flipfile procura atualizações alguns segundos depois de abrir; se houver uma, clique em **Update Now** na janela. Você também pode escolher **Check for Updates…** no menu da bandeja, ou rodar `brew upgrade --cask flipfile` / `winget upgrade wcksnrdn.flipfile`. Uma cópia instalada pela Microsoft Store é atualizada pela própria Store.

</details>

<details>
<summary><b>Um arquivo não foi convertido. O que eu faço?</b></summary>

O balão ao lado do círculo diz o que falhou e por quê, arquivo por arquivo. As soluções comuns estão em [Troubleshooting](README.md#for-developers) (em inglês). Se não resolver, [abra uma issue](https://github.com/wcksnrdn/flipfile/issues) com o tipo de arquivo e o seu sistema.

</details>

<br>

## Para desenvolvedores

Como rodar, compilar e testar o flipfile, a estrutura do projeto, como ele funciona, os motores do Office em detalhe e a solução de problemas estão no [README em inglês](README.md#for-developers). Relatos de bugs, ideias e pull requests são bem-vindos: leia primeiro o [CONTRIBUTING.md](CONTRIBUTING.md).

<br>

## Agradecimentos

O flipfile se apoia em ótimos trabalhos de código aberto: [Tauri](https://tauri.app), [Typst](https://typst.app), [PDFium](https://pdfium.googlesource.com/pdfium/) (via [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries)), [whisper.cpp](https://github.com/ggml-org/whisper.cpp) e o [Whisper](https://github.com/openai/whisper) da OpenAI, [Silero VAD](https://github.com/snakers4/silero-vad), [Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN), [RestoreFormer++](https://github.com/wzhouxiff/RestoreFormerPlusPlus), [4xFaceUpSharpLDAT](https://github.com/Phhofm/models), [YuNet](https://github.com/opencv/opencv_zoo), [ONNX Runtime](https://onnxruntime.ai), [Symphonia](https://github.com/pdeljanov/Symphonia), [lopdf](https://github.com/J-F-Liu/lopdf), [oxipng](https://github.com/shssoichiro/oxipng), [rav1e](https://github.com/xiph/rav1e), [4xNomos8kSC](https://github.com/Phhofm/models/releases/tag/4xNomos8kSC), [FBCNN](https://github.com/jiaxi-jiang/FBCNN), [DDColor](https://github.com/piddnad/DDColor), [zip](https://github.com/zip-rs/zip2), [sevenz-rust2](https://github.com/hasenbanck/sevenz-rust2), [jxl-oxide](https://github.com/tirr-c/jxl-oxide) e [ttf-parser](https://github.com/harfbuzz/ttf-parser). As licenças dos modelos estão em [`src-tauri/models/LICENSES.md`](src-tauri/models/LICENSES.md).

<br>

<div align="center">

<img src="src-tauri/icons/128x128.png" width="64" alt="">

**flipfile** &nbsp;·&nbsp; Drop. Flip. Done.

[**Baixar grátis**](https://github.com/wcksnrdn/flipfile/releases/latest) &nbsp;·&nbsp; [flipfile.satria.cloud](https://flipfile.satria.cloud)

<sub>[MIT](LICENSE) © wcksnrdn</sub>

<sub>Este software é baseado em parte no trabalho do Independent JPEG Group.</sub>

</div>
