<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="120" alt="flipfile 图标">

# flipfile

### 拖入文件，指向格式，完成。

**住在你桌面上的文件转换器，只是一个玻璃圆圈。**<br>
照片、PDF、Word、Excel、PowerPoint、数据、视频、音频、扫描件和录音，<br>
**全部在你自己的电脑上**完成转换、压缩、放大和转写。<br>
无需上传。无需账号。无需等待。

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

<img src="docs/media/hero.webp" width="100%" alt="flipfile 介绍动画：一张 HEIC 照片卡片落到玻璃圆环上翻转成 JPG，随后越翻越快，每翻一次留下一张卡片，直到所有格式和工具的卡片组成一面墙，计数器超过 150；一道波浪翻转整面墙，卡片背面拼出 flipfile 的标志和名字，旁边是 No uploads、No account、Free & open source；最后卡片折回成第一张">

<br>

[English](README.md) · **简体中文** · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Bahasa Indonesia](README.id.md) · [Bahasa Melayu](README.ms.md)

[**下载**](#download) &nbsp;·&nbsp; [新功能](#whats-new) &nbsp;·&nbsp; [功能](#features) &nbsp;·&nbsp; [使用方法](#how-to-use) &nbsp;·&nbsp; [格式](#supported-formats) &nbsp;·&nbsp; [隐私](#privacy--security) &nbsp;·&nbsp; [常见问题](#faq) &nbsp;·&nbsp; [网站](https://flipfile.satria.cloud)

</div>

> [!NOTE]
> 本文译自[英文 README](README.md)，可能落后于最新版本。按钮、菜单和圆环扇区的名称保留英文，与应用中显示的完全一致。

<br>

<a id="whats-new"></a>

## 0.16 版新功能

> [!TIP]
> **可搜索的 PDF。** 把扫描的 PDF 或文档照片拖到 **Searchable**（Office → PDF Tools，macOS 和 Windows）上，其中的文字就可以搜索、选中和复制，页面外观与之前完全一样。

- **更多 PDF 工具**：**Numbers** 为每页加页码，**Watermark** 添加你自己的文字，**Pages** 在圆圈旁的卡片中重新排序、旋转或删除页面。合并后的 PDF 会保留可填写的表单和书签。[详情 ↓](#office-word-excel-powerpoint)
- **Liquid glass** *（macOS）*：圆圈现在是透明玻璃，Ring Workshop 背后也有真正的玻璃效果。
- **Ring Look** *（macOS）*：Ring Workshop 中的配色主题（Midnight、Ocean、Violet、Rose、Sunset、Forest，或你自己的颜色），还可以调节扇区的磨砂程度和 Workshop 的深浅。
- **Show in Dock** *（macOS）*：在菜单栏菜单中取消勾选，flipfile 就只留在菜单栏中。由 [@beckermattan](https://github.com/beckermattan) 提议。

完整详情见 [CHANGELOG](CHANGELOG.md)（英文）。

<br>

## 为什么选择 flipfile

<table>
<tr>
<td width="33%" valign="top">

### 🔒 隐私优先
每一次转换都在你的电脑上完成。文件从不离开电脑，没有账号，没有遥测，断开 Wi-Fi 也照常工作。

</td>
<td width="33%" valign="top">

### ⚡ 即时完成
不用上传，不用排队，没有"下载将在 30 秒后开始"。拖到圆圈上，指向格式，松手。结果就出现在原文件旁边。

</td>
<td width="33%" valign="top">

### 🧰 无所不能
150 多种格式和工具：iPhone 的 HEIC、PDF ⇄ Word、Excel 和 PowerPoint → PDF、数据格式、视频、音频、OCR、压缩、放大、去背景、字幕和转写稿。

</td>
</tr>
<tr>
<td width="33%" valign="top">

### ✦ AI 在你的电脑上运行
**Transcribe**（Whisper）、**AI Upscale**（基于 Real-ESRGAN + 人脸修复）和 **AI Summary**（Apple Intelligence）都在本地运行。不用点数，不走云端，没有水印。

</td>
<td width="33%" valign="top">

### 🖨️ 像 Office 一样的 Office
Word、Excel 和 PowerPoint 转出的 PDF 与原文件一致，**无需安装任何软件**：flipfile 自带排版引擎，装有 Office 或 LibreOffice 时也会调用它们。

</td>
<td width="33%" valign="top">

### 💸 免费且开源
MIT 许可，由 GitHub Actions 公开构建，每个安装包都附带校验和与签名的构建来源证明。支持 Mac、Windows 和 Linux。

</td>
</tr>
</table>

<details>
<summary><b>flipfile 与在线转换器对比</b></summary>

| | **flipfile** | 常见在线转换器 |
|---|---|---|
| 文件去向 | 哪儿也不去：在你的电脑上转换 | 上传到别人的服务器 |
| 账号、注册 | 无 | 大文件通常需要 |
| 免费时长、文件大小、每日次数限制 | 无 | 常见 |
| 排队等待 | 无 | 免费版常见 |
| 水印和广告 | 无 | 常见 |
| 离线可用 | 是 | 否 |
| 价格 | 免费（MIT） | 免费额度，之后订阅 |

</details>

<br>

## 实际演示

<table>
<tr>
<td width="50%" valign="top">

**拖动、指向、松手**<br>
<sub>朝某个格式移动，对应扇区亮起，松手。结果出现在原文件旁边。</sub>

<img src="docs/media/drag.webp" width="100%" alt="把 HEIC 照片拖到 flipfile 上并在 JPG 处松手">

</td>
<td width="50%" valign="top">

**压缩前先看大小**<br>
<sub>拖动时按住 ⌥ Option / Alt：选一个级别，松手前就能看到结果大小。</sub>

<img src="docs/media/compress.webp" width="100%" alt="按住 Option 显示压缩圆环；照片缩小了 85%">

</td>
</tr>
<tr>
<td width="50%" valign="top">

**整批一次完成**<br>
<sub>选中十张照片，一起拖入，看着它们逐个完成。</sub>

<img src="docs/media/batch.webp" width="100%" alt="十张照片同时转换为 WEBP，每张都打上对勾">

</td>
<td width="50%" valign="top">

**可编辑的 PDF → Word**<br>
<sub>表格、分栏、页眉和图片都会重建，而不是贴成图片。</sub>

<img src="docs/media/pdf.webp" width="100%" alt="一份 PDF 转成 Word 后打开，表格和两栏内容被高亮显示">

</td>
</tr>
<tr>
<td width="50%" valign="top">

**扫描件和照片 → 文字**<br>
<sub>WORD OCR 用你电脑自带的文字识别读取收据和扫描页面。</sub>

<img src="docs/media/ocr.webp" width="100%" alt="一张收据照片变成可编辑的 Word 文档">

</td>
<td width="50%" valign="top">

**离线可用**<br>
<sub>关掉 Wi-Fi：一切照常转换，因为从来不上传任何东西。</sub>

<img src="docs/media/offline.webp" width="100%" alt="从菜单栏关闭 Wi-Fi">

</td>
</tr>
</table>

<br>

<a id="features"></a>

## 功能

| | 功能 | 作用 | 支持平台 |
|---|---|---|---|
| 🗜️ | [**压缩级别**](#compress-levels) | 照片、PDF、Word/Excel/PowerPoint、OpenDocument、EPUB、GIF、视频和录音，四个级别，松手前显示大小 | macOS · Windows *（Linux：托盘预设）* |
| 🎙️ | [**Transcribe**](#transcribe) | 录音和视频 → SRT/VTT/ASS 字幕、LRC 同步歌词，或 TXT、Word、Markdown 转写稿，99 种语言；字幕文件可互相转换 | macOS · Windows · Linux |
| 🗂️ | [**压缩包**](#archives) | 文件和文件夹 → ZIP、7Z、TAR.GZ、TAR.XZ、TAR.ZST、TAR.BZ2；解压 ZIP、7Z、RAR、TAR、GZ、ISO 等；在压缩包格式之间转换 | macOS · Windows · Linux |
| 🔤 | [**字体**](#fonts) | TTF/OTF ⇄ WOFF ⇄ WOFF2，保留所有表 | macOS · Windows · Linux |
| 🔍 | [**AI Upscale**](#ai-upscale) | 照片放大 2× 或 4×，纹理真实、人脸高清、色彩不变；文档和截图的文字重新清晰排版；黑白照片上色 | macOS · Windows · Linux |
| ✦ | [**AI Summary**](#ai-summary) | 讲解任何文档或录音：标题、要点、数据、待办事项；还可以提问 | 支持 Apple Intelligence 的 macOS 26 |
| 📄 | [**Office**](#office-word-excel-powerpoint) | Word ⇄ PDF、Excel → PDF、PowerPoint ⇄ PDF/Word/图片、任何内容 → 幻灯片 | macOS · Windows · Linux |
| 🔤 | [**WORD OCR**](#office-word-excel-powerpoint) | 文档扫描件和照片 → 可编辑的 Word | macOS · Windows |
| 🎨 | [**Photo Editor**](#photo-editor) | 在圆圈旁调整、套用风格、裁剪、旋转、翻转和缩放照片，以全分辨率保存 | macOS · Windows · Linux |
| 🖼️ | [**照片**](#photos) | 20 种图片格式，包括 HEIC、AVIF、JPEG XL、EXR、RAW；去背景、变换、方形、GIF、ICO/ICNS | macOS · Windows · Linux |
| 🎬 | [**视频和音频**](#video--audio) | MP4、MOV、WEBM、MKV、AVI、FLV、GIF 片段；静音、提取音频、1080p/720p；11 种音频格式 | macOS · Windows · Linux *（部分需要 `ffmpeg`）* |
| 🧩 | [**Ring Workshop**](#make-it-yours) | 重新排列圆环、自建圆环、切换工作区配置 | macOS · Windows · Linux |

<a id="compress-levels"></a>

### 压缩级别

拖动时按住 <kbd>⌥ Option</kbd>（macOS）或 <kbd>Alt</kbd>（Windows）。圆环会显示四个压缩级别 **Light · Balanced · Strong · Extreme**，旁边是尺寸预设 **50% · 1080p · 720p · Original**。指向一个级别，圆圈会**在你松手前**告诉你结果，例如 `4.2 MB → 610 KB` 和 `−85% · Fine detail softens · max 1920 px`；每个级别的扇区也会显示预计大小。这些级别还可以通过 **Ring Workshop**（*Compress* 类别）放到任何圆环上，同样显示大小，无需按键。

| 级别 | 照片 | PDF *（其中的图片；文字保持清晰且可选中）* | Word、Excel、PowerPoint、OpenDocument *（其中的图片，按显示尺寸）* | EPUB | GIF 动图 | 视频（MP4） | 录音（M4A） |
|---|---|---|---|---|---|---|---|
| **Light** | 看起来一样 | 图片 200 dpi | 图片 200 dpi | 图片最大 2400 px | 保留每一帧，颜色精确 | 看起来一样，最高 1080p | 160 kbps |
| **Balanced** | 很难看出区别 | 图片 150 dpi | 图片 150 dpi | 图片最大 1800 px | 颜色减少 | 略柔和，最高 1080p | 128 kbps |
| **Strong** | 细节变柔和，最大 1920 px | 图片 110 dpi | 图片 110 dpi | 图片最大 1400 px | 最大 480 px | 更柔和，720p | 96 kbps |
| **Extreme** | 明显柔化，最大 1280 px | 图片 72 dpi | 图片 72 dpi | 图片最大 1000 px | 帧数减半，最大 320 px | 运动时有色块，480p | 48 kbps 单声道 |

- **文档依旧是文档**：`.docx` 压缩后仍是 `.docx`，文字、样式、公式、图表、宏和版式都不变。和 Word 自带的 *Compress Pictures* 一样，每张图片按其在文档中的显示尺寸（含裁剪）缩放到该级别的分辨率；从 Balanced 起，以 PNG 粘贴的照片会变为 JPEG（截图和透明图片仍为 PNG）；演示文稿中的视频和录音使用该级别的码率。适用于 DOCX、XLSX、PPTX（及其宏和模板变体）、ODT、ODS、ODP、ODG 和 EPUB。已签名的文档保持不动，因为任何改动都会破坏签名；旧版 `.doc`、`.xls` 和 `.ppt` 需先另存为新格式。
- **GIF 仍是动图**：每帧只保存变化的部分，更小时使用一个共享调色板。
- **Camera RAW、PSD 和 JPEG 2000** 在 macOS 和 Windows 上所有级别都会转为 JPG（`CR2 → JPG`）。
- **实测而非估算**：照片、PDF、文档和 GIF 会先在内存中压缩以得到大小；视频和录音（包括演示文稿中的）按时长计算（`≈`，Mac 上视频误差约 5% 以内）。
- **绝不比原文件更大**：无法再缩小的文件会被复制并标记为 "Already compact"。结果以 `name_compressed.ext` 保存在原文件旁边。
- **有利时保留原格式**：JPG、WebP、AVIF 和 HEIC 保持原格式；PNG 和 TIFF 在 Light 级别保持无损，从 Balanced 起变为 JPG（透明时为 WebP），并会提示（`PNG → JPG`）。
- **macOS 和 Windows 内置支持**：已安装 `ffmpeg` 时用它重新编码视频和录音，否则在 macOS 上使用 AVFoundation（硬件编码，47 秒的 1080p 视频只需 2–8 秒），在 Windows 上使用 Media Foundation；Linux 上需要 `ffmpeg`。竖屏视频保持竖屏。
- **气泡给出总结**：松手后显示大小、节省量、**收益**（节省的空间，现在符合哪些上传和附件限制）和**代价**，并有按钮可显示结果。

> 在 Windows 上，从文件资源管理器拖动时按住 Alt 通常表示"创建快捷方式"；flipfile 只读取被拖动的文件，从不移动、链接或修改原文件。Linux 没有 Option/Alt 圆环（Wayland 不允许应用读取另一个应用获得焦点时按住的按键）：请改为在 Ring Workshop 中把压缩级别添加到某个圆环上。

<a id="transcribe"></a>

### Transcribe

把讲座、会议、WhatsApp 语音消息或视频拖到 **Music → Transcribe**（或 **Video → Tools → Subtitles**）上，flipfile 会用原来的语言写下说话内容。

- **字幕**：**SRT**、**VTT** 或 **ASS**，以视频命名（`lecture.mp4` → `lecture.srt`），播放器会直接加载。每句一条字幕，长句在逗号后断开，每条不超过两行、七秒。
- **同步歌词**：供音乐播放器使用的 **LRC**，每句一行（`song.mp3` → `song.lrc`）。
- **字幕文件也行**：把 `.srt`、`.vtt`、`.ass`、`.ssa`、`.lrc` 或 YouTube 的 `.sbv` 文件拖到同一个圆环上，它会被转换而不是转写，并保留换行和斜体。可读取 UTF-8、UTF-16 和旧版 Windows 编码。
- **转写稿**：**TXT**、**Word** 或 **Markdown**，分成短段落，每段的时间戳与该段第一个词相差不超过约三分之一秒（`meeting_transcript.docx`）。
- **只保留语音**：先去掉静音、音乐和噪声（Silero VAD），所以一分钟的安静或一首歌不会变成编造的句子。
- **任何录音**：MP3、M4A、WAV、FLAC、OGG 和 Opus 语音消息、AIFF、CAF，以及 MP4、MOV、MKV 和 WebM 的声音，都由 flipfile 自己读取；其他格式通过系统或 `ffmpeg`。最长 5 小时。
- **99 种语言**，自动识别（印尼语、英语、爪哇语、马来语、日语……）。它按听到的内容书写，所以人名和术语可能按读音拼写。
- **再提炼要点**：在支持 Apple Intelligence 的 Mac 上，把录音拖到 **AI ✦**，一次完成转写和摘要。
- **私密又快速**：OpenAI 的 [Whisper](https://github.com/openai/whisper) `small` 模型（约 190 MB，内置于 flipfile）通过 [whisper.cpp](https://github.com/ggml-org/whisper.cpp) 运行：在 Apple 芯片上使用 GPU，其他平台使用处理器。圆圈会显示进度。

<sub>macOS 13 Ventura 或更高版本，Windows 10 或更高版本，Linux（x86-64 处理器需支持 AVX2，即 2013 年以后的处理器）。</sub>

<a id="ai-upscale"></a>

### AI Upscale

把图片拖到 **Upscale**（*Photo → Tools*）上，再选择它的类型。照片和文字需要的东西正好相反：照片需要画出细节，文字则不能凭空捏造任何一个字。所以分成三种：

- **Photo 2× · 4×**：照片变大*且*变好，保持自己的颜色。
  - **原有的颜色，稍微更鲜活**：颜色仍是照片自己的；暗淡的颜色多一点活力，画面多一点通透，绝不改变色相。
  - **近看清晰自然**：[Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN) x4plus 与 [4xNomos8kSC](https://github.com/Phhofm/models/releases/tag/4xNomos8kSC)（在真实照片上进一步训练的 x4plus）融合：放大查看时，树叶、织物和皮肤依旧清晰，仍然像照片；JPEG 压缩痕迹被清除，略微模糊的照片会被锐化。
  - **高清人脸**：先找出每张人脸（Mac 上用 Vision，其他平台用 [YuNet](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet)），再由 [4xFaceUpSharpLDAT](https://github.com/Phhofm/models/releases/tag/4xFaceUpDAT_Series) 绘制：眼睛、睫毛、眉毛、头发和皮肤都很清晰，眼镜、首饰和五官保持原样。较小或受损的人脸先由 [RestoreFormer++](https://github.com/wzhouxiff/RestoreFormerPlusPlus) 修复。
- **Text 2× · 4×**：文档、截图、聊天记录和海报。先读取文字（Mac 上用 Vision，Windows 用系统自带的 OCR），每个确定识别出的词都会以最接近的字体、字号、粗细和墨色**重新排版**，清晰地写在图片自己的背景上（蓝色的表格行仍是蓝色）。先清除 JPEG 噪点（[FBCNN](https://github.com/jiaxi-jiang/FBCNN)）；图形和线条按原样放大。只有两次识别一致、且是真实的词（或数字、日期、地址）时才会重新排版；不确定的词、艺术字和很小的文字保留原有像素并锐化。绝不凭空捏造任何词。
- **Plain 2× · 4×**：只放大，保留纹理和人脸，颜色完全不变。

要给黑白或棕褐色照片上色，把它拖到 **Colorize**（*Photo → Tools*）上：[DDColor](https://github.com/piddnad/DDColor) 添加颜色，照片保留原有的光影和细节。已经是彩色的照片保持不变。

格式与原文件相同（`photo_2x.jpg` 仍是 JPG，`logo_4x.png` 保留透明），结果最高 **2 亿像素（200 MP）**。全部在你的硬件上运行：Mac 上用 Neural Engine 和 GPU，Windows 上用任意 DirectX 12 GPU（DirectML），Linux 上用处理器。

Upscale Photo 画出的是合理的细节，而不是还原相机从未拍到的内容；Upscale Text 重新排版文字，所以字体是最接近的开源字体或系统字体，不一定是原字体。

<sub>Upscale Text 在 macOS 和 Windows 上重新排版文字；在 Linux 上（暂无系统 OCR）会如实放大并清理文字。</sub>

<a id="ai-summary"></a>

### AI Summary

没时间读一份 40 页的报告？把它拖到大厅里的 **AI ✦** 上。圆圈旁会打开一个玻璃面板，**Apple Intelligence** 当场为你讲解：文档类型、标题、最该知道的一件事、要点、关键数据（金额、日期、截止时间）、待办事项（谁、何时）以及主题。

- **任何文档**：PDF、Word、PowerPoint、Excel、Markdown、网页、电子书、文字的扫描件和照片，以及录音和视频（先转写）。
- **长文档也行**：分段阅读，边读边显示笔记；一本书会先浓缩成最有代表性的段落。
- **随便问**：输入问题或点选推荐问题，答案直接来自文档本身（或者如实回答"文档中没有提到"）。
- **你的语言**：用文档本身的语言写成；点一下即可翻译成你 Mac 的语言，也能切换回来。
- **保存下来**：复制（`⌘C`）或在原文件旁另存为 `name_summary.md`（`⌘S`）。

<sub>需要搭载 Apple 芯片、macOS 26 或更高版本并已开启 Apple Intelligence 的 Mac。其他平台上不会出现这个扇区。</sub>

<a id="office-word-excel-powerpoint"></a>

### Office：Word、Excel、PowerPoint

<img align="right" src="docs/media/excel-to-pdf.webp" width="44%" alt="flipfile 从 Excel 打印的损益表，使用印尼盾会计格式，合计带双下划线">

- **Word → PDF**，分页与 Word 一致；**PDF → Word** 可编辑（真正的表格、分栏、页眉页脚、自动页码）。
- **Excel → PDF**，与 Excel 打印的效果一样：页面设置、重复标题行、合并单元格、徽标，以及**与 Excel 显示完全一致的数字**，包括会计格式和印尼盾格式，并使用你所在地区的分隔符。
- **PowerPoint → PDF / 图片 / Word 讲义**（含演讲者备注），以及**任何内容 → PowerPoint**：PDF、照片、文档和表格都能变成幻灯片。
- **合并 PDF**：把几个 PDF（也可以加上照片）拖到 **PDF** 上，它们会按拖入顺序合并成一个 PDF。页面原样复制，文字仍是文字；照片会得到与周围文档同样大小的页面。
- **WORD OCR**：文档扫描件和照片变成可编辑的 Word，由你电脑自带的文字识别读取，扫描图保留在文字后面，印章和签名都还在。
- **文档和数据**：Markdown、TXT、HTML、RTF、EPUB、ODT；Excel、CSV、TSV、JSON、YAML、XML、SQL 和 Markdown 表格，任意方向互转。
- **PDF 工具**（Office → PDF）：**Split** 把每页拆成单独的 PDF，**Rotate** 把所有页面旋转 90 度（文件中其他内容不变），提取其中的 **Images**（照片以 PDF 中保存的原始 JPEG 导出，每页都有的徽标只导出一次），以及 **Unlock** 能自由打开但禁止打印或复制的 PDF。需要密码才能打开的 PDF 仍保持锁定。拖到 **PDF** 上的多个 PDF 会被合并，并保留可填写的表单和书签。
- **Searchable**（Office → PDF）：扫描的 PDF 或文档照片变成文字可搜索、可选中、可复制的 PDF。每个词由你电脑自带的文字识别读出，并以不可见的方式写在扫描图上，所以页面看起来完全没变 *（macOS 和 Windows）*。
- **Numbers** 和 **Watermark**（Office → PDF）：在每页底部加页码，或把你自己的文字（"CONFIDENTIAL"、"DRAFT"）以浅色半透明的方式横贯每一页。两者在旋转过的页面上也保持正向。
- **Pages**（Office → PDF）：PDF 的页面在圆圈旁的卡片中打开；拖动调整顺序、旋转或删除部分页面，然后在原文件旁保存为新的 PDF。每一页都原样保留，包括文字、链接和表单字段。

安装了 Microsoft Office 或 LibreOffice 时会使用它们；否则由 flipfile 自己的引擎（基于 [Typst](https://typst.app) 和 PDFium）完成。**两种情况都无需安装任何东西。**[引擎详情（英文）↓](README.md#office-in-detail)

<br clear="right">

<a id="photos"></a>

### 照片

- **20 种格式**可读写：JPG、PNG、WebP、HEIC、AVIF、JPEG XL、TIFF、BMP、GIF、ICO、ICNS、TGA、EXR、HDR、QOI、PPM、SVG；可读取 PSD、JPEG 2000 和 camera RAW。
- **Remove BG** *（macOS 14+）*：由 macOS Vision 离线抠出主体，生成透明 PNG。
- **压缩到目标大小**（1 MB · 500 KB · 200 KB · 100 KB）或**无损压缩**、**变换**（旋转、翻转、灰度）、**Square 1:1**（JPG/BMP 补白色，其他补透明）、用多张照片生成 **GIF 动图**、用照片生成 **Slides**、**Clean EXIF**（删除 GPS 和相机信息，JPG 和 PNG 无损）。
- **动图仍是动图**：动态 GIF、WebP 或 PNG 转为 GIF、WEBP 或 PNG 时保留每一帧及其时间（动态 GIF 转为 WebP 通常只有原大小的一小部分；PNG 会变成 APNG）。
- **颜色保持准确**：Display P3 照片（iPhone、Mac 截图）会转换为 sRGB，在任何地方看起来都一样。

<a id="photo-editor"></a>

### Photo Editor

把照片拖到 **Edit**（*Photo* 圆环）上，它会在圆圈旁的卡片中打开。

- **Adjust**：亮度、对比度、饱和度和色温，每项都有能直观显示效果的滑轨。双击滑块即可重置。
- **Looks**：Vivid、Bright、Warm、Cool、Dramatic、Fade、Mono 和 Noir，每种都在你的照片上预览。风格会设置滑块，你可以继续微调。
- **Crop & Rotate**：拖动四角，或锁定比例（Square、4:5、3:4、2:3、9:16、4:3、3:2、16:9、原始比例）；旋转和翻转时裁剪框会跟着变化。
- **Resize**：精确的宽度或高度、75 / 50 / 25 %，或最长边（3840 · 2560 · 1920 · 1280 · 1080 px）。照片在屏幕上缩小以显示新尺寸，并且绝不放大。
- **Undo / redo**（<kbd>⌘ Z</kbd> / <kbd>⇧ ⌘ Z</kbd>，Windows 和 Linux 上为 <kbd>Ctrl Z</kbd> / <kbd>Ctrl Y</kbd>），按住 <kbd>\\</kbd> 或 **Hold to compare** 查看调整前的样子，**Cancel** 会在丢弃修改前先询问。
- **Save** 在原文件旁写出 `photo_edited.jpg`，全分辨率并保持原格式（HEIC、带透明的 PNG、WebP……；camera RAW 和 PSD 转为 JPG）；圆圈显示 **Saved**，点击即可显示文件。<kbd>⌘ S</kbd> / <kbd>Ctrl S</kbd> 保存后可继续编辑。
- **S · M · L** 和右下角的拖柄可调整编辑器大小，并会记住。

预览与保存的照片使用同样的计算方式，所见即所得。

<a id="video--audio"></a>

### 视频和音频

- **视频**：MP4、MOV、WEBM、MKV、AVI、FLV 和 **GIF 片段**；**Mute**、**提取音频**、**1080p / 720p**、**Compress**、**Subtitles**。
- **音频**：MP3、WAV、M4A（AAC）、FLAC、OGG、AIFF、OPUS、AAC、CAF、ALAC、WMA；把视频拖到任意音频格式上即可提取音轨。
- **系统允许时内置支持**：有 `ffmpeg` 时会使用它（支持所有格式和工具）。没有时，macOS 可自行转换 WAV、M4A、AAC、ALAC、FLAC、AIFF、CAF、MP4 和 MOV，并完成 Mute、1080p、720p 和 Compress；Windows 可完成 MP4、Mute、1080p、720p 和 Compress。Windows 上的其他音频转换，以及 Linux 上的视频和音频，需要 `ffmpeg`。

<a id="archives"></a>

### 压缩包

把文件或整个文件夹拖到大厅里的 **Files** 上。

- **打包**：**ZIP**、**7Z**、**TAR.GZ**，以及 **More** 下的 TAR、TAR.XZ、TAR.ZST 和 TAR.BZ2。拖入的所有内容会放进旁边的一个压缩包：文件夹为 `Photos.zip`，单个文件为 `report.zip`，多个文件为 `Archive.zip`。文件夹保留结构、修改时间、权限和链接；`.DS_Store` 和 `Thumbs.db` 会被排除。ZIP 让每个文件各用一个核心压缩，照片、视频等已压缩的文件原样存储；7Z 在所有核心上使用 LZMA2。
- **解压**：ZIP（包括 Deflate64、BZip2、LZMA、XZ、Zstandard）、7Z、TAR、TAR.GZ、TAR.XZ、TAR.ZST、TAR.BZ2、TAR.LZ，以及单独的 `.gz`、`.xz`、`.zst`、`.bz2` 文件，都由 flipfile 自己读取。RAR、ISO、CAB、XAR、CPIO 和 DEB 用系统自带的解压工具打开（macOS，以及 Windows 11 上的 RAR）。只包含一个文件或文件夹的压缩包会直接给你那个文件或文件夹；否则会生成一个以压缩包命名的文件夹。
- **转换**：把压缩包拖到另一种压缩包格式上，内容不变地转换（`photos.rar` → `photos.zip`）。
- **密码**：**ZIP · password**（在 Files 圆环上）和 **7Z · password**（在 More 下）用 AES-256 加密你拖入的内容；7Z 还会隐藏文件名。flipfile 会让你输入两次密码，并且从不保存。拖到它们上面的压缩包会得到一个加密副本（`photos_locked.zip`）。**Extract** 会询问加密 ZIP 或 7Z 的密码，输错会再问一次。接收方可以用 flipfile、7-Zip、WinRAR 或 Keka 打开 AES 加密的 ZIP；macOS 和旧版 Windows 自带的解压工具只支持旧的 ZipCrypto 方式。
- **任何下载都安全**：不会在目标文件夹之外写入任何内容（没有 "zip slip"），指向外部的链接会被丢弃，会塞满磁盘的压缩包会被停止，失败时也不会留下解压一半的文件。有密码保护的压缩包会被如实告知。

<a id="fonts"></a>

### 字体

**Files → Fonts** 把桌面字体转成网页字体，也能转回来：**WOFF2**（最小，用于网站）、**WOFF**，或用于安装的 **TTF/OTF**。TrueType 轮廓按 WOFF2 的设计方式重写（与 Google 编码器使用的变换相同），所以 400 KB 的 TTF 通常会变成约 140 KB。所有表都原样保留，因此微调信息（hinting）、字距、可变轴和彩色字形都不受影响。桌面格式取决于字体轮廓：TrueType 输出 `.ttf`，PostScript（CFF）输出 `.otf`。字体集合（`.ttc`）不支持转换。

<a id="make-it-yours"></a>

### 打造你自己的 flipfile

- **Ring Workshop**（<kbd>⌘ ,</kbd> / <kbd>Ctrl ,</kbd>）：重新排列每个圆环，或切换到 3–10 个槽位、直接打开的 **Direct Ring**。内置配置（*Designer & Web*、*Developer & Data*、*Office & Docs*、*Creator & Media*），也可以自建。
- 用 <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd> **粘贴**图片或复制的文件；在任何地方用 <kbd>⌘ ⇧ K</kbd> / <kbd>Ctrl ⇧ K</kbd> **显示或隐藏** flipfile。
- **菜单栏 / 托盘**：**Keep on Top**（圆圈始终在其他窗口之上）、**Show in Dock**（macOS）、最近的转换、**Undo**（结果移到废纸篓，可以恢复）、默认尺寸和质量。
- **一键更新**，经过签名和校验，在应用内完成。
- **原生玻璃效果**：macOS 26 上是透明的 Liquid Glass，并可在 Ring Workshop 中选择配色主题；Windows 和 Linux 上是几乎不透明的圆圈，在任何窗口上方标签都清晰易读。

<br>

<a id="download"></a>

## 下载

从 **[Releases](https://github.com/wcksnrdn/flipfile/releases/latest)** 获取最新版本（约 600 MB，Linux 上最多 700 MB：大部分是用于放大、上色和转写的 AI 模型）。

| 你的电脑 | 安装方式 |
|---|---|
| **macOS**（Apple 芯片和 Intel） | `brew install wcksnrdn/tap/flipfile` |
| **Windows** 10 / 11 | `winget install wcksnrdn.flipfile` · 或 `flipfile_x.y.z_x64-setup.exe` |
| 搭载 Apple 芯片（M1–M4）的 Mac | `flipfile_x.y.z_aarch64.dmg` |
| 搭载 Intel 的 Mac | `flipfile_x.y.z_x64.dmg` |
| **Linux** | Debian/Ubuntu `.deb` · Fedora `.rpm` · 任意发行版 `.AppImage` |

或者一行命令：

```bash
# macOS & Linux
curl -fsSL https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.sh | sh
```

```powershell
# Windows 10 / 11 (PowerShell)
irm https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.ps1 | iex
```

<details>
<summary><b>首次启动："can't be verified" 或 "Windows protected your PC"</b></summary>

flipfile 还没有经过 Apple 公证，也没有 Windows 代码签名（这需要付费证书），所以第一次启动需要多点一下：

- **macOS**：打开 flipfile，点 **Done**，然后前往 **System Settings → Privacy & Security** 并点击 **Open Anyway**。只需一次。
- **Windows**：点击 **More info → Run anyway**。
- **Linux**：`sudo apt install ./flipfile_*.deb`、`sudo dnf install ./flipfile-*.rpm`，或对 AppImage 执行 `chmod +x` 后运行。

</details>

<details>
<summary><b>验证你下载的文件</b></summary>

上面的警告只表示还没有付费证书，并不代表检测到了任何问题。你可以自己检查文件：

- **构建来源**：每个安装包都由 GitHub Actions 从打了标签的提交构建，并附带签名证明。`gh attestation verify flipfile_x.y.z_aarch64.dmg --repo wcksnrdn/flipfile` 会显示构建它的工作流和提交，文件被改动过则验证失败。
- **校验和**：用 `shasum -a 256 -c SHA256SUMS.txt --ignore-missing` 与发布页上的 `SHA256SUMS.txt` 比对（Windows：`certutil -hashfile <file> SHA256`）。
- **离线测试**：关掉 Wi-Fi；所有功能依然可用。

详情见 [SECURITY.md](SECURITY.md#verify-your-download)（英文）。

</details>

<br>

<a id="how-to-use"></a>

## 使用方法

1. 把文件**拖**到玻璃圆圈上。周围会打开**大厅**：**Photo · Office · Video · Music · Files**（在支持 Apple Intelligence 的 Mac 上还有 **AI ✦**）。
2. **指向**一个房间进入，再指向某个格式或工具。每个 **Back ‹** 扇区都正好在你进来的位置，返回只需轻轻一动。
3. **松手。**结果出现在原文件旁边。点击圆圈即可显示它。

拖动时按住 <kbd>⌥ Option</kbd> / <kbd>Alt</kbd>，会改为显示**压缩级别**和尺寸预设。

<details>
<summary><b>每个圆环的每个扇区</b></summary>

| 圆环 | 扇区 |
|---|---|
| **大厅** | **Photo** · **Office** · **Video** · **Music** · **Files** · **AI ✦** *（摘要，macOS）* |
| **Photo** | JPG · PNG · WEBP · HEIC · PDF · **Edit** *（Photo Editor）* · **Formats •••** · **Tools ✦** · Back ‹ |
| **Photo → Formats** | AVIF · TIFF · GIF · BMP · ICO *（多尺寸）* · ICNS *（macOS）* · **Pro / 3D •••** · Back ‹ |
| **Photo → Formats → Pro / 3D** | JPEG · TGA *（游戏）* · EXR *（32f HDR）* · HDR *（RGBE）* · QOI *（快速）* · JXL *（无损）* · PPM *（netpbm）* · SVG *（嵌入）* · Back ‹ |
| **Photo → Tools** | **Compress** *（目标大小）* · **Remove BG** *（macOS）* · **Upscale** *（Photo · Text · Plain，2× / 4×）* · **Colorize** *（黑白）* · **Transform** · **Square 1:1** · **GIF anim** · **Slides** *（pptx）* · **Clean EXIF** · Back ‹ |
| **Photo → Tools → Compress** | Auto · 1 MB max · 500 KB max · 200 KB max · 100 KB max · Lossless · Back ‹ |
| **Photo → Tools → Transform** | Rotate 90° › · Rotate ‹ 90° · Rotate 180° · Flip horiz · Flip vert · B&W gray · Back ‹ |
| **Office** | PDF · WORD *（docx）* · **WORD OCR** · EXCEL *（xlsx）* · **SLIDES** *（pptx）* · CSV · **Docs •••** · **Data •••** · **PDF Tools ✦** · Back ‹ |
| **Office → Docs** | MD · TXT · HTML · RTF · EPUB · ODT · Back ‹ |
| **Office → Data** | JSON · TSV · YAML · XML · SQL *（insert）* · MD *（表格）* · Back ‹ |
| **Office → PDF Tools** | Split *（拆页）* · Rotate *（90° ›）* · Images *（提取）* · Unlock *（解除限制）* · Searchable *（OCR）* · Numbers · Watermark · Pages *（整理）* · Back ‹ |
| **Video** | MP4 · MOV · WEBM · MKV · AVI · **GIF** *（片段）* · **Tools ✦** · Back ‹ |
| **Video → Tools** | **Compress** · **Mute** · **Audio** *（提取）* · **1080p** · **720p** · FLV · **Subtitles ✦** · Back ‹ |
| **Music** | MP3 · WAV · M4A *（AAC）* · FLAC · OGG · **More •••** · **Transcribe ✦** · Back ‹ |
| **Music → More** | AIFF · OPUS · AAC · CAF · ALAC *（无损）* · WMA · Back ‹ |
| **Transcribe** / **Subtitles** | SRT *（字幕）* · VTT *（网页字幕）* · LRC *（歌词）* · ASS *（带样式）* · TXT *（转写稿）* · WORD *（转写稿）* · MD *（笔记）* · Back ‹ |
| **Files** | ZIP · 7Z *（最小）* · TAR.GZ · **Extract** *（解压）* · ZIP *（密码）* · **More •••** · **Fonts** · Back ‹ |
| **Files → More** | TAR *（不压缩）* · TAR.XZ *（小）* · TAR.ZST *（快）* · TAR.BZ2 · 7Z *（密码）* · Back ‹ |
| **Files → Fonts** | TTF/OTF *（桌面）* · WOFF *（网页）* · WOFF2 *（网页，小）* · Back ‹ |
| **⌥ / Alt 圆环** | **Light** · **Balanced** · **Strong** · **Extreme** · 50% · 1080p · 720p · Original |

只有在你*进入*某个扇区时圆环才会切换，所以手不动时它不会来回跳动。

</details>

<details>
<summary><b>键盘快捷键</b></summary>

| 快捷键 | 操作 |
|---|---|
| <kbd>⌘ ⇧ K</kbd> / <kbd>Ctrl ⇧ K</kbd> | 在任何地方显示 / 隐藏 flipfile |
| <kbd>⌘ ,</kbd> / <kbd>Ctrl ,</kbd> | 打开 / 关闭 Ring Workshop |
| <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd> | 粘贴图片或复制的文件 |
| <kbd>⌥ Option</kbd> / <kbd>Alt</kbd> *（拖动时按住）* | 压缩级别（含大小）和尺寸预设 |
| <kbd>Esc</kbd> | 取消粘贴、关闭 Ring Workshop，或取消 Photo Editor |
| <kbd>⌘ Q</kbd> / <kbd>Ctrl Q</kbd> | 退出 |

</details>

<details>
<summary><b>粘贴、结果、托盘和默认尺寸</b></summary>

**粘贴**：点击圆圈，按 <kbd>⌘ V</kbd> / <kbd>Ctrl V</kbd>，指向一个格式并**点击**。复制的图片会以 `Clipboard 2026-10-20 at 14.03.12.png` 保存到 **Downloads**；复制的文件会在原文件旁边转换，和拖入完全一样。按 <kbd>Esc</kbd> 或点击中心即可取消。

**转换之后**：几秒内点击圆圈可显示结果；按住并拖动圆圈可以把它移到任何位置。圆圈旁的气泡会逐个文件说明失败原因，以及一次压缩的收益和代价。

**菜单栏 / 托盘**

| 菜单项 | 作用 |
|---|---|
| Show / Hide flipfile | 把窗口调到最前，或隐藏它 |
| Keep on Top | 圆圈始终在其他窗口之上 |
| Show in Dock | *（macOS）* 取消勾选后 flipfile 只在菜单栏中，不出现在 Dock 和 Cmd+Tab 中 |
| Ring Workshop… | 自定义圆环、工作区配置，以及（macOS 上的）Ring Look |
| Recent Conversions | 最近 10 个结果；点击即可显示。*Clear History* 清空列表 |
| Undo Last Conversion | 把最近的结果移到 **废纸篓 / 回收站**，仍可恢复 |
| Resize, Quality | 所有转换的默认设置（见下文） |
| Check for Updates… | 立即检查新版本 |
| Quit flipfile | 退出应用 |

在 macOS 上图标会适配浅色和深色菜单栏；在 Windows 上左键单击显示/隐藏，右键打开菜单；在 Linux 上菜单是唯一入口。

**所有转换的默认尺寸和质量**（托盘菜单）：

| Resize | Quality *（JPG、AVIF、PDF）* |
|---|---|
| Original Size *（默认）* | Best (95%) |
| 50% | High (90%) *（默认）* |
| Max 3840 px (4K) | Balanced (80%) |
| Max 1920 px (Full HD) | Smaller File (65%) |
| Max 1280 px (HD) | |
| Max 800 px | |

修改后，圆圈会显示一个小标记，例如 `1080p · 80%`。图片从不放大。⌥ / Alt 圆环中的**尺寸预设**：直接拖到上面会以原格式调整照片尺寸；或者先指向一个预设、松开按键，再拖到某个格式上，就能同时调整尺寸*并*转换。

</details>

<br>

<a id="supported-formats"></a>

## 支持的格式

超过 **150 种格式、工具和转换**，全部在你的电脑上处理。

<details open>
<summary><b>📸 照片和图片</b></summary>

| 格式 | 扩展名 | 读取 | 写入 | 说明 |
|---|---|:---:|:---:|---|
| **JPEG / JPG** | `.jpg`, `.jpeg` | ✓ | ✓ | High/Best 下保留完整色彩分辨率；体积优先的质量使用 MS-SSIM 调优 |
| **PNG** | `.png` | ✓ | ✓ | 无损；Compress 和 Lossless 时使用多核 `oxipng` 优化 |
| **WebP** | `.webp` | ✓ | ✓ | 有损（遵循 Quality）并针对截图调优，或无损 |
| **HEIC / HEIF** | `.heic`, `.heif` | ✓ | ✓ *（macOS）* | Display P3 / sRGB；macOS 上硬件编码 |
| **AVIF** | `.avif` | ✓ | ✓ | AV1 压缩；macOS 用系统编码器，其他平台用 rav1e |
| **TIFF** | `.tiff`, `.tif` | ✓ | ✓ | Compress 时使用 Deflate 无损压缩 |
| **BMP** | `.bmp` | ✓ | ✓ | 无 alpha 通道时为 24 位 |
| **GIF** | `.gif` | ✓ | ✓ | 单帧；多张照片 → GIF 动图 |
| **Windows ICO** | `.ico` | ✓ | ✓ | 一个图标包含 16–256 px |
| **Apple ICNS** | `.icns` | — | ✓ | 16–1024 px 视网膜尺寸 |
| **SVG** | `.svg` | — | ✓ | 包裹无损 PNG 数据的 SVG |
| **TGA** | `.tga` | ✓ | ✓ | 游戏和视觉特效纹理，24/32 位 |
| **OpenEXR** | `.exr` | ✓ | ✓ | 32 位浮点 HDR |
| **Radiance HDR** | `.hdr` | ✓ | ✓ | RGBE HDR |
| **QOI** | `.qoi` | ✓ | ✓ | 快速无损 |
| **JPEG XL** | `.jxl` | ✓ | ✓ | 所有平台都能读取有损和无损；写入为无损 |
| **Netpbm PPM** | `.ppm` | ✓ | ✓ | Portable Pixmap |
| **Photoshop PSD** | `.psd` | ✓ *（系统编解码器）* | — | 合并图层后的图像 |
| **JPEG 2000** | `.jp2`, `.j2k` | ✓ *（系统编解码器）* | — | |
| **Camera RAW** | `.dng`, `.cr2`, `.cr3`, `.nef`, `.arw`, `.orf`, `.rw2`, `.raf` | ✓ *（系统编解码器）* | — | Canon、Nikon、Sony、Apple、Fuji、Olympus、Panasonic |

</details>

<details>
<summary><b>✨ 照片工具</b></summary>

| 工具 | 扇区 | 作用 |
|---|---|---|
| **压缩级别** | ⌥ / Alt 圆环 | Light · Balanced · Strong · Extreme，松手前显示大小 |
| **压缩到目标大小** | `1 MB` · `500 KB` · `200 KB` · `100 KB` | 严格小于该大小，按需先降低质量再降低分辨率 |
| **Lossless / Auto** | `Lossless` · `Auto` | 用 `oxipng` / 无损 WebP / Deflate 压缩且不改动任何像素，或自动生成更小的文件 |
| **AI Upscale** | `Upscale ›` `Photo` · `Text` · `Plain`（2× / 4×） | Photo：纹理和人脸，原有色彩更鲜活一点；Text：读取文字并清晰地重新排版；Plain：只放大。格式不变，最高 200 MP |
| **AI Colorize** | `Colorize` | 为黑白或棕褐色照片上色（DDColor），尺寸和格式不变 |
| **去背景** | `Remove BG` *（macOS 14+）* | 通过 macOS Vision 把主体放到透明 PNG 上 |
| **变换** | `Rotate` · `Flip` · `B&W` | 以文件原格式旋转 90°/180°、翻转、转灰度 |
| **Square 1:1** | `Square 1:1` | 不裁剪地补成正方形（JPG/BMP 补白色，其他补透明） |
| **GIF 动图** | `GIF anim` | 多张照片 → 一个循环 GIF |
| **Slides** | `Slides` | 一张照片 → 一张 16:9 幻灯片；多张 → 一份演示文稿 |
| **清除元数据** | `Clean EXIF` | 删除 EXIF、GPS、XMP、IPTC 和注释；JPG 和 PNG 无损，保留色彩配置文件 |

</details>

<details>
<summary><b>📄 文档和 Office</b></summary>

| 格式 | 扩展名 | 读取 | 写入 | 说明 |
|---|---|:---:|:---:|---|
| **PDF** | `.pdf` | ✓ | ✓ | 内置 Typst 和 PDFium；→ 可编辑的 Word、幻灯片或图片（200 dpi）；多个 PDF 和照片 → 一个合并的 PDF |
| **Word** | `.docx` | ✓ | ✓ | 版式、表格、样式、图片；→ PDF、PPTX、MD、TXT、HTML、RTF、EPUB、ODT |
| **WORD OCR** | 扫描件和照片 → `.docx` | ✓ | ✓ | macOS Vision / Windows OCR，扫描图保留为背景 |
| **旧版 Word** | `.doc`, `.dot` | ✓ | — | 安装了 Word 或 LibreOffice 时通过它们处理 |
| **PowerPoint** | `.pptx`, `.ppsx`, `.pptm`, `.potx` | ✓ | ✓ | → PDF、图片、Word 讲义、大纲；任何内容 → 幻灯片 |
| **旧版 PowerPoint** | `.ppt`, `.pps`, `.pot`, `.odp` | ✓ | — | 通过 PowerPoint 或 LibreOffice（`.odp` 大纲为内置） |
| **Markdown / TXT / HTML / RTF / EPUB / ODT** | `.md`, `.txt`, `.html`, `.rtf`, `.epub`, `.odt` | ✓ | ✓ | 任意方向互转，也可 → Word、PDF、幻灯片 |
| **AI Summary** *（macOS）* | 任何文档、扫描件、录音 | ✓ | `.md` | 本机 Mac 上的 Apple Intelligence |

</details>

<details>
<summary><b>📊 电子表格和数据</b></summary>

| 格式 | 扩展名 | 读取 | 写入 | 说明 |
|---|---|:---:|:---:|---|
| **Excel** | `.xlsx`, `.xlsm` | ✓ | ✓ | 按 Excel 的数字格式把每个工作表打印为 PDF |
| **旧版 Excel 和 Calc** | `.xls`, `.xlt`, `.ods` | ✓ | — | 通过 Excel 或 LibreOffice |
| **CSV / TSV** | `.csv`, `.tsv`, `.tab` | ✓ | ✓ | 自动识别分隔符；保留前导零 |
| **JSON / YAML / XML** | `.json`, `.yaml`, `.yml`, `.xml` | ✓ | ✓ | 记录 ⇄ 表格 |
| **SQL** | `.sql` | — | ✓ | 由任意表格生成 `CREATE TABLE` + `INSERT INTO` |
| **Markdown 表格** | `.md` | ✓ | ✓ | GitHub 风格 |

</details>

<details>
<summary><b>🎬 视频、🎵 音频和 🎙️ 语音</b></summary>

| 格式 / 工具 | 读取 | 写入 | 说明 |
|---|:---:|:---:|---|
| **MP4**（H.264 + AAC）、**MOV**、**WEBM**（VP9 + Opus）、**MKV**、**AVI**、**FLV** | ✓ | ✓ | |
| **GIF 片段** | ✓ | ✓ | 12 fps，Lanczos 缩放 |
| **Compress**（级别或 Video → Tools）、**Mute**、**提取音频**、**1080p**、**720p** | ✓ | ✓ | macOS 和 Windows 内置 Mute 和 Compress |
| **MP3**、**WAV**、**M4A (AAC)**、**FLAC**、**OGG**、**AIFF**、**OPUS**、**AAC**、**CAF**、**ALAC**、**WMA** | ✓ | ✓ | 拖入视频即可提取音轨 |
| **字幕 / 转写稿** | 录音和视频 | SRT · VTT · ASS · LRC · SBV · TXT · DOCX · MD | Whisper `small`，99 种语言 |
| **字幕文件** | SRT · VTT · ASS/SSA · LRC · SBV | SRT · VTT · ASS · LRC · SBV · TXT · DOCX · MD | 转换而非转写 |

*安装了 `ffmpeg` 时会使用它（支持所有格式和工具）。没有时：macOS 可处理 WAV、M4A、AAC、ALAC、FLAC、AIFF、CAF、MP4、MOV、Mute、1080p、720p 和 Compress；Windows 可处理 MP4、Mute、1080p、720p 和 Compress；Linux 上视频和音频需要 `ffmpeg`。字幕和转写稿在所有平台上都自行读取声音。*

</details>

<details>
<summary><b>🗂️ 压缩包</b></summary>

| 格式 | 扩展名 | 读取 | 写入 | 说明 |
|---|---|:---:|:---:|---|
| **ZIP** | `.zip`, `.zipx` | ✓ | ✓ | 所有核心并行 Deflate；可读取 Deflate64、BZip2、LZMA、XZ、Zstandard、PPMd |
| **7-Zip** | `.7z` | ✓ | ✓ | LZMA2 固实压缩，所有核心并行；可读取 LZMA、BZip2、Deflate、PPMd、Zstandard |
| **TAR** | `.tar` | ✓ | ✓ | GNU 和 POSIX，长文件名，链接 |
| **TAR.GZ / .XZ / .ZST / .BZ2 / .LZ** | `.tar.gz`, `.tgz`, `.tar.xz`, `.txz`, `.tar.zst`, `.tar.bz2`, `.tar.lz` | ✓ | ✓ *（LZ 除外）* | XZ 和 Zstandard 使用所有核心 |
| **单个压缩文件** | `.gz`, `.xz`, `.zst`, `.bz2`, `.lz` | ✓ | — | `server.log.gz` → `server.log` |
| **RAR、ISO、CAB、XAR、CPIO、DEB、.Z** | `.rar`, `.iso`, `.cab`, … | ✓ | — | 通过系统自带的解压工具（bsdtar）；RAR 支持 macOS 和 Windows 11 |
| **字体** | `.ttf`, `.otf`, `.woff`, `.woff2` | ✓ | ✓ | WOFF2 使用 glyf 变换；各表原样保留 |

</details>

<details>
<summary><b>结果保存在哪里</b></summary>

flipfile **从不覆盖**文件。名称已被占用时会追加 `_2`、`_3`……

| 操作 | 结果 |
|---|---|
| 把 `photo.png` 转为 JPG | `photo_converted.jpg`（在原文件旁边） |
| 多张图片或多个 PDF → PDF / 多张图片 → PowerPoint | `firstfile_merged.pdf` / `firstimage_merged.pptx` |
| Word / Excel / PowerPoint → PDF | `report_converted.pdf` |
| PDF → Word | `report_converted.docx` |
| 多页 PDF 或 Word → PNG | 文件夹 `document_pages/`，内含 `page-01.png`…… |
| 压缩级别、目标大小、无损 | `photo_compressed.jpg` · `photo_200kb.jpg` · `photo_lossless.png` |
| AI upscale | `photo_2x.jpg` / `photo_4x.jpg` |
| 去背景 / 清除元数据 | `photo_nobg.png` / `photo_clean.jpg` |
| 旋转 / 翻转 / 灰度 / 方形 | `photo_rotated.jpg` · `photo_flipped.jpg` · `photo_grayscale.jpg` · `photo_square.jpg` |
| 多张图片 → GIF 动图 | `firstimage_animated.gif` |
| 视频 → GIF / Mute / 1080p | `clip_animated.gif` · `clip_muted.mp4` · `clip_1080p.mp4` |
| Transcribe → SRT / VTT / TXT / Word / MD | `clip.srt` · `clip.vtt` · `clip_transcript.txt` · `clip_transcript.docx` · `clip_transcript.md` |
| AI Summary | `report_summary.md` |
| Files → ZIP / 7Z / TAR.GZ | `Photos.zip`（一个文件夹）· `report.zip`（一个文件）· `Archive.zip`（多个） |
| Extract | 压缩包内的那个文件或文件夹，或以压缩包命名的文件夹 |
| PDF → Split / Rotate / Images / Unlock | 文件夹 `report_pages/` · `report_rotated.pdf` · 文件夹 `report_images/` · `report_unlocked.pdf` |
| 字体 → WOFF2 / WOFF / TTF | `Brand.woff2` · `Brand.woff` · `Brand.ttf`（同名，放在旁边） |
| 字幕文件 → 其他格式 | `film.vtt` · `film.ass` · `film.lrc` · `film_transcript.txt` |
| 从剪贴板粘贴的图片 | `~/Downloads/Clipboard 2026-10-20 at 14.03.12.png` |

</details>

<details>
<summary><b>各平台说明</b></summary>

| | macOS | Windows | Linux |
|---|---|---|---|
| HEIC / AVIF 输入 | 内置（ImageIO） | 来自 Microsoft Store 的免费 **HEIF Image Extensions**（AVIF 还需 **AV1 Video Extension**）；缺少时 flipfile 会提示 | 暂不支持 |
| HEIC 输出 | ✓ | — | — |
| ⌥ / Alt 压缩圆环 | ✓ | ✓ | 托盘菜单预设 |
| 无 `ffmpeg` 时的视频 | MP4、MOV、Mute、1080p、720p、Compress | MP4、Mute、1080p、720p、Compress | 需要 `ffmpeg` |
| 无 `ffmpeg` 时的音频 | WAV、M4A、AAC、ALAC、FLAC、AIFF、CAF | 仅压缩级别 | 需要 `ffmpeg` |
| Remove BG | macOS 14+ | — | — |
| WORD OCR | Vision | Windows.Media.Ocr | — |
| AI Summary | macOS 26 + Apple Intelligence | — | — |
| AI Upscale | Neural Engine + GPU | DirectX 12 GPU（DirectML） | CPU |
| Upscale Text 重新排版 | Vision OCR | Windows.Media.Ocr | —（如实放大） |
| Transcribe | Apple 芯片上用 GPU | CPU | CPU（AVX2） |
| 玻璃效果 | 原生 Liquid Glass（macOS 26+），之前为模糊效果 | 几乎不透明（CSS） | 几乎不透明（CSS） |

</details>

<br>

<a id="privacy--security"></a>

## 隐私与安全

flipfile **离线**工作：文件从不离开你的电脑，没有账号，没有遥测。唯一自动发出的网络请求是检查更新：它从本仓库的 GitHub Releases 读取 `latest.json`，不会发送任何关于你或你的文件的信息；只有带维护者签名的更新才会被安装。除此之外，只有当你在 Ring Workshop 中选择下载时，才会从 Hugging Face 下载 Translate 的翻译模型。AI 摘要由 Apple Intelligence 的**设备端**模型生成，转写和放大使用内置模型，同样不上传任何内容。

<details>
<summary><b>保存的数据详情</b></summary>

应用数据文件夹中有两个小文件：

| 文件 | 内容 |
|---|---|
| `history.json` | 最近 50 次转换的路径（用于 *Recent Conversions* 和 *Undo*） |
| `settings.json` | 你的 Resize 和 Quality 选择、Keep on Top 和 Show in Dock |

| 系统 | 应用数据文件夹 |
|---|---|
| macOS | `~/Library/Application Support/com.satria.flipfile/` |
| Windows | `%APPDATA%\com.satria.flipfile\` |
| Linux | `~/.local/share/com.satria.flipfile/` |

你的 Ring Workshop 布局、工作区配置和 Ring Look 保存在应用窗口自己的存储（`localStorage`）中，位于你的电脑上。从剪贴板粘贴的图片会先写入应用的缓存文件夹；该副本会在下次粘贴时被替换，并在每次启动时清除。托盘菜单中的 *Clear History* 会清空 `history.json`。拖过窗口的文件可能会被读取以估算压缩后的大小，但在你松手之前绝不会被转换，也不会在其旁边写入任何内容。

</details>

<details>
<summary><b>逐层安全防护</b></summary>

flipfile 会打开来自任何地方的文件，因此在设计上即使某一层出了问题也依然安全。

| 层 | 防护 |
|---|---|
| **Content Security Policy**（`tauri.conf.json`） | 界面只能运行应用自己的脚本、样式和字体文件。没有 `eval`，没有内联脚本或事件处理器，没有远程图片、框架或网络请求。`default-src 'none'`。 |
| **开发服务器 CSP**（`vite.config.ts`） | `tauri dev` 从 Vite 开发服务器获得同样的策略（热重载所需的内联脚本/样式除外）。 |
| **冻结原型** | `freezePrototype` 阻止 webview 中的原型污染攻击。 |
| **最小权限能力**（`capabilities/`） | 界面只能监听事件、读取缩放比例、移动窗口、显示文件以及调用 flipfile 自己的命令。摘要面板和通知气泡只能做各自的事。其他一律拒绝。 |
| **应用命令受 ACL 约束**（`build.rs`） | flipfile 自己的命令在 `AppManifest` 中声明，因此能力配置对它们的约束与插件命令相同。 |
| **仅限用户授权的文件**（`src-tauri/src/state/grants.rs`） | 后端只转换用户真正拖入或粘贴的文件，这些文件在界面看到之前就从原生事件中记录下来。输出文件夹由 Rust 决定，绝不由界面决定。 |
| **输入检查** | 粘贴图片的文件名会被清理；窗口几何参数会做范围检查。 |
| **内存安全的解码** | 图片在 Rust 中解码；HEIC/AVIF 由操作系统解码；PDF 由固定在已知版本的 PDFium 解码。 |
| **固定版本的下载**（`scripts/fetch-*.mjs`） | PDFium、AI 模型和 ONNX Runtime 都用 SHA-256 固定，每次构建都会重新校验；任何不匹配都会中止构建。 |
| **安全地运行 Office 应用**（`src-tauri/src/office/apps.rs`） | 文件路径作为参数传入，绝不拼接进脚本文本；每次运行都有时间限制；LibreOffice 使用私有的临时配置。读取 Word 文档时有大小限制（防 zip 炸弹），从不跟随外部链接，文本在排版前会转义。 |
| **AI 在独立进程中运行**（`src-tauri/intelligence/main.swift`） | Apple Intelligence 在一个小型辅助程序 `flipfile-ai` 中运行，它只拿到文档的文字，别无其他。模型卡死或崩溃也不会拖垮应用。 |
| **离线** | 没有遥测，没有远程内容；webview 只能与应用本身通信。 |

请**只从本仓库的 GitHub Releases** 下载 flipfile（或从指向它们的 Homebrew tap 和 Winget 下载）。如需报告安全漏洞，请不要公开提交 issue；请参阅 [SECURITY.md](SECURITY.md)。

</details>

<br>

<a id="faq"></a>

## 常见问题

<details>
<summary><b>flipfile 真的免费吗？</b></summary>

是的。它以 MIT 许可开源：没有试用期，没有 Pro 版，没有水印，不需要账号。

</details>

<details>
<summary><b>它会把我的文件上传到哪里吗？</b></summary>

不会。每一次转换、压缩、放大、转写和摘要都在你的电脑上完成。关掉 Wi-Fi，一切照常工作。它唯一自动发出的请求是向 GitHub Releases 检查更新。只有当你在 Ring Workshop 中选择下载时，才会从 Hugging Face 下载翻译模型。

</details>

<details>
<summary><b>为什么下载包有大约 600 MB？</b></summary>

它自带 AI 模型，这样就不需要之后再下载，也不用把任何东西发到服务器：Whisper（转写）约 190 MB，放大和人脸修复约 140 MB，Upscale Photo、Upscale Text（含它用来排版的开源字体）和 Colorize 约 300 MB，另外还有 PDFium 和用于 Office 文档的 Typst 排版引擎。在 Windows 和 Linux 上还捆绑了 ONNX Runtime。

</details>

<details>
<summary><b>我需要 Microsoft Office、LibreOffice 或 ffmpeg 吗？</b></summary>

文档不需要：flipfile 有自己的 Word、Excel 和 PowerPoint 引擎（旧版 `.doc`/`.xls`/`.ppt` 文件需要 Office 或 LibreOffice）。视频和音频取决于系统：macOS 自己就能处理常见格式，Windows 能处理 MP4、Mute、1080p、720p 和 Compress，Linux 需要 `ffmpeg`（`sudo apt install ffmpeg`）。安装 `ffmpeg` 后所有平台都能使用全部格式和工具。Transcribe 处理常见格式时从不需要它。

</details>

<details>
<summary><b>为什么我的 Mac 或 PC 第一次会弹出警告？</b></summary>

flipfile 还没有使用付费的 Apple Developer ID 或 Windows 代码签名证书签名，所以 Gatekeeper 和 SmartScreen 认不出发布者。它并没有被标记为任何问题；一次性的点击步骤见[首次启动](#download)，自行检查文件的方法见[验证你下载的文件](#download)。

</details>

<details>
<summary><b>哪些功能需要 Mac？</b></summary>

AI Summary 需要支持 Apple Intelligence 的 Mac（macOS 26，Apple 芯片）；Remove BG 需要 macOS 14+；HEIC 输出仅限 macOS。WORD OCR 支持 macOS 和 Windows。其他功能，包括 Transcribe、AI Upscale 和压缩级别，在 Windows 上也都能用。在 Linux 上，文档、照片、Transcribe 和 AI Upscale 开箱即用；视频和音频需要 `ffmpeg`，⌥ / Alt 圆环暂不可用（请使用托盘菜单中的 Resize / Quality）。

</details>

<details>
<summary><b>如何更新？</b></summary>

flipfile 启动几秒后会检查更新；有新版本时，在对话框中点击 **Update Now**。也可以在托盘菜单中选择 **Check for Updates…**，或运行 `brew upgrade --cask flipfile` / `winget upgrade wcksnrdn.flipfile`。从 Microsoft Store 安装的版本由 Store 负责更新。

</details>

<details>
<summary><b>有文件没转换成功，怎么办？</b></summary>

圆圈旁的气泡会逐个文件说明失败的内容和原因。常见的解决方法见 [Troubleshooting](README.md#for-developers)（英文）；否则请[提交 issue](https://github.com/wcksnrdn/flipfile/issues)，并注明文件类型和你的操作系统。

</details>

<br>

## 开发者

如何运行、构建和测试 flipfile，项目结构、工作原理、Office 引擎细节和故障排除，请参阅[英文 README](README.md#for-developers)。欢迎提交 bug 报告、想法和 pull request；请先阅读 [CONTRIBUTING.md](CONTRIBUTING.md)。

<br>

## 致谢

flipfile 建立在许多优秀的开源项目之上：[Tauri](https://tauri.app)、[Typst](https://typst.app)、[PDFium](https://pdfium.googlesource.com/pdfium/)（通过 [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries)）、[whisper.cpp](https://github.com/ggml-org/whisper.cpp) 和 OpenAI 的 [Whisper](https://github.com/openai/whisper)、[Silero VAD](https://github.com/snakers4/silero-vad)、[Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN)、[RestoreFormer++](https://github.com/wzhouxiff/RestoreFormerPlusPlus)、[4xFaceUpSharpLDAT](https://github.com/Phhofm/models)、[YuNet](https://github.com/opencv/opencv_zoo)、[ONNX Runtime](https://onnxruntime.ai)、[Symphonia](https://github.com/pdeljanov/Symphonia)、[lopdf](https://github.com/J-F-Liu/lopdf)、[oxipng](https://github.com/shssoichiro/oxipng)、[rav1e](https://github.com/xiph/rav1e)、[4xNomos8kSC](https://github.com/Phhofm/models/releases/tag/4xNomos8kSC)、[FBCNN](https://github.com/jiaxi-jiang/FBCNN)、[DDColor](https://github.com/piddnad/DDColor)、[zip](https://github.com/zip-rs/zip2)、[sevenz-rust2](https://github.com/hasenbanck/sevenz-rust2)、[jxl-oxide](https://github.com/tirr-c/jxl-oxide) 和 [ttf-parser](https://github.com/harfbuzz/ttf-parser)。模型许可证列在 [`src-tauri/models/LICENSES.md`](src-tauri/models/LICENSES.md) 中。

<br>

<div align="center">

<img src="src-tauri/icons/128x128.png" width="64" alt="">

**flipfile** &nbsp;·&nbsp; Drop. Flip. Done.

[**免费下载**](https://github.com/wcksnrdn/flipfile/releases/latest) &nbsp;·&nbsp; [flipfile.satria.cloud](https://flipfile.satria.cloud)

<sub>[MIT](LICENSE) © wcksnrdn</sub>

<sub>本软件部分基于 Independent JPEG Group 的工作。</sub>

</div>
