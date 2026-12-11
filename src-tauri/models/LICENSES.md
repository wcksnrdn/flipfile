# AI models in flipfile

## AI upscaling

flipfile's AI upscaling (Photo → Tools → Upscale: Photo, Text and Plain, 2× / 4×) runs
the same models on every system: as Core ML models on the Mac, as ONNX models (run by
ONNX Runtime) on Windows and Linux. They are converted from the authors' published
weights by `scripts/upscale-model/convert.py` and `export_onnx.py`, with model code
written for flipfile (`compact.py`, `dat.py`, `restoreformer.py`, `rrdbnet.py`) or, for DDColor and FBCNN, the authors' own code at build time; no source
code from the original repositories is included in the app.

| Model file (Mac / Windows and Linux) | Model | Authors | Licence |
|---|---|---|---|
| `upscale.mlmodelc` / `upscale.onnx` | Real-ESRGAN general x4v3 (denoise 0.5) | Xintao Wang et al. | BSD-3-Clause, [`LICENSE-Real-ESRGAN.txt`](LICENSE-Real-ESRGAN.txt) |
| `upscale-photo.mlmodelc` / `upscale-photo.onnx` | Upscale Photo's and Plain's detailed upscaler: Real-ESRGAN x4plus (70%) blended with 4xNomos8kSC (30%, x4plus trained further on photos) | Xintao Wang et al.; Philip Hofmann (Phhofm) | BSD-3-Clause, [`LICENSE-Real-ESRGAN.txt`](LICENSE-Real-ESRGAN.txt); CC-BY-4.0, [`LICENSE-Nomos8kSC.txt`](LICENSE-Nomos8kSC.txt) |
| `upscale-text.mlmodelc` / `upscale-text.onnx` | RealESRNet x4plus, Upscale Text's shapes | Xintao Wang et al. | BSD-3-Clause, [`LICENSE-Real-ESRGAN.txt`](LICENSE-Real-ESRGAN.txt) |
| `dejpeg.mlmodelc` / `dejpeg.onnx` | FBCNN (color), removes JPEG artefacts | Jiaxi Jiang, Kai Zhang, Radu Timofte | Apache-2.0, [`LICENSE-FBCNN.txt`](LICENSE-FBCNN.txt) |
| `colorize.mlmodelc` / `colorize.onnx` | DDColor (paper tiny), Colorize: colours black-and-white photos | Xiaoyang Kang, Tao Yang, Wenqi Ouyang, Peiran Ren, Lingzhi Li, Xuansong Xie | Apache-2.0, [`LICENSE-DDColor.txt`](LICENSE-DDColor.txt) |
| `faces.mlmodelc` / `faces.onnx` | RestoreFormer++ | Zhouxia Wang, Jiawei Zhang, Tianshui Chen, Wenping Wang, Ping Luo | Apache-2.0, [`LICENSE-RestoreFormerPlusPlus.txt`](LICENSE-RestoreFormerPlusPlus.txt) |
| `faces-upscale.mlmodelc` / `faces-upscale.onnx` | 4xFaceUpSharpLDAT (DAT), a 4x upscaler for faces | Philip Hofmann (Phhofm) | CC-BY-4.0, [`LICENSE-FaceUp.txt`](LICENSE-FaceUp.txt) |
| — / `yunet.onnx` | YuNet face detector (`face_detection_yunet_2026may.onnx`, unchanged) | Shiqi Yu et al. | MIT, [`LICENSE-YuNet.txt`](LICENSE-YuNet.txt) |

Changes from the original works: the weights were converted to Core ML and ONNX; the
compact upscaler is an even blend of `realesr-general-x4v3` and
`realesr-general-wdn-x4v3`; the photo upscaler is 70% x4plus and 30% 4xNomos8kSC by
weight (network interpolation); it, RealESRNet, FBCNN and DDColor are stored in
float16, RestoreFormer++ and 4xFaceUpSharpLDAT with 8-bit weights. The Mac finds faces with its own Vision framework
instead of YuNet.

- Real-ESRGAN: https://github.com/xinntao/Real-ESRGAN
- RestoreFormer++: https://github.com/wzhouxiff/RestoreFormerPlusPlus
  (Z. Wang et al., "RestoreFormer++: Towards Real-World Blind Face Restoration from
  Undegraded Key-Value Pairs", IEEE TPAMI 2023)
- 4xFaceUpSharpLDAT: https://github.com/Phhofm/models/releases/tag/4xFaceUpDAT_Series
  (network: Z. Chen et al., "Dual Aggregation Transformer for Image Super-Resolution",
  ICCV 2023; trained by Philip Hofmann on his FaceUp dataset, made from FFHQ)
- 4xNomos8kSC: https://github.com/Phhofm/models/releases/tag/4xNomos8kSC (network:
  Real-ESRGAN's RRDBNet, X. Wang et al., ICCVW 2021; trained further by Philip Hofmann on
  his Nomos8k dataset, with JPEG compression and slight blur)
- FBCNN: https://github.com/jiaxi-jiang/FBCNN (J. Jiang, K. Zhang, R. Timofte, "Towards
  Flexible Blind JPEG Artifacts Removal", ICCV 2021)
- DDColor: https://github.com/piddnad/DDColor (X. Kang et al., "DDColor: Towards
  Photo-Realistic Image Colorization via Dual Decoders", ICCV 2023)
- YuNet: https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet
  (W. Wu, H. Peng, S. Yu, "YuNet: A Tiny Millisecond-level Face Detector", Machine
  Intelligence Research 2023)

### Upscale Text

Upscale Text reads a picture's writing with the operating system's own text recognition
(Vision on macOS, Windows.Media.Ocr on Windows) and types each word it is sure of again
in the closest of these open fonts, bundled in `fonts/` with their licences:

| Fonts | Licence |
|---|---|
| Liberation Sans, Serif and Mono 2.1.5 (Red Hat; metric twins of Arial, Times New Roman and Courier New) | SIL OFL 1.1, [`fonts/LICENSE-Liberation.txt`](fonts/LICENSE-Liberation.txt) |
| Gelasio (a metric twin of Georgia) | SIL OFL 1.1, [`fonts/LICENSE-Gelasio.txt`](fonts/LICENSE-Gelasio.txt) |
| Carlito and Caladea (metric twins of Calibri and Cambria) | SIL OFL 1.1, [`fonts/LICENSE-Carlito.txt`](fonts/LICENSE-Carlito.txt), [`fonts/LICENSE-Caladea.txt`](fonts/LICENSE-Caladea.txt) |
| DejaVu Sans 2.37 | Bitstream Vera licence, [`fonts/LICENSE-DejaVu.txt`](fonts/LICENSE-DejaVu.txt) |
| Inter 4.1, Roboto 3, Noto Sans, Open Sans | SIL OFL 1.1, [`fonts/LICENSE-Inter.txt`](fonts/LICENSE-Inter.txt), [`fonts/LICENSE-Roboto.txt`](fonts/LICENSE-Roboto.txt), [`fonts/LICENSE-NotoSans.txt`](fonts/LICENSE-NotoSans.txt), [`fonts/LICENSE-OpenSans.txt`](fonts/LICENSE-OpenSans.txt) |

Gelasio, Noto Sans and Open Sans are static Regular and Bold instances of their published
variable fonts (fontTools); the others are unchanged. Where the system has them, its own
Arial, Helvetica, Georgia, Times New Roman, Verdana, Tahoma, Trebuchet MS, Courier New,
Segoe UI and Calibri are used too (read, not bundled).

A word must also be a real word: in `words.txt`, Indonesian and English words from the
Leipzig Corpora Collection (CC BY, [`LICENSE-words.txt`](LICENSE-words.txt)), or, on a
Mac, in its own spelling dictionaries.

### The upscaling engine on Windows and Linux

ONNX Runtime 1.24.4 (Microsoft, MIT licence; `onnxruntime/LICENSE-onnxruntime.txt` and
`ThirdPartyNotices-onnxruntime.txt` next to it in the app). On Windows it runs the models
on the GPU through DirectML, Microsoft's redistributable component for Windows apps
(`onnxruntime/LICENSE-DirectML.txt`). Both come unchanged from Microsoft's official
releases, verified by SHA-256 (`scripts/fetch-onnxruntime.mjs`). ONNX Runtime's
telemetry is switched off.

## Extend

Photo → Tools → Extend paints the new edges of a photo with big-lama (LaMa), on every
system: as a Core ML model on the Mac (float16), built from the TorchScript export of
big-lama that IOPaint publishes by `scripts/upscale-model/lama.py`, and on Windows and
Linux as the ONNX export Carve publishes (`lama_fp32.onnx`), unchanged. No source code
of LaMa is included in the app.

| Model file (Mac / Windows and Linux) | Model | Authors | Licence |
|---|---|---|---|
| `lama.mlmodelc` / `lama.onnx` | big-lama, Resolution-robust Large Mask Inpainting with Fourier Convolutions | Roman Suvorov, Elizaveta Logacheva et al. (Samsung Research) | Apache-2.0, [`LICENSE-LaMa.txt`](LICENSE-LaMa.txt) |

- LaMa: https://github.com/advimman/lama
- ONNX export: https://huggingface.co/Carve/LaMa-ONNX (Apache-2.0)

## Transcribe (speech to text)

Music → Transcribe and Video → Tools → Subtitles (and AI summaries of recordings) write
down what is said with OpenAI's Whisper, on every system.

| Model file | Model | Authors | Licence |
|---|---|---|---|
| `whisper-small.bin` | Whisper `small` (multilingual, 244 M parameters), in whisper.cpp's GGML format with 5-bit weights (`ggml-small-q5_1.bin`, unchanged) | Alec Radford, Jong Wook Kim, Tao Xu, Greg Brockman, Christine McLeavey, Ilya Sutskever (OpenAI) | MIT, [`LICENSE-Whisper.txt`](LICENSE-Whisper.txt) |
| `whisper-vad.bin` | Silero VAD v6.2.0, the voice activity detector that finds the speech in a recording first, in whisper.cpp's GGML format (`ggml-silero-v6.2.0.bin`, unchanged) | Silero Team | MIT, [`LICENSE-Silero-VAD.txt`](LICENSE-Silero-VAD.txt) |

- Whisper: https://github.com/openai/whisper (A. Radford et al., "Robust Speech
  Recognition via Large-Scale Weak Supervision", ICML 2023)
- The GGML file: https://huggingface.co/ggerganov/whisper.cpp, verified by SHA-256
  (`scripts/fetch-models.mjs`)
- Silero VAD: https://github.com/snakers4/silero-vad; the GGML file:
  https://huggingface.co/ggml-org/whisper-vad, verified by SHA-256 the same way

The engine is whisper.cpp with ggml (The ggml authors, MIT licence,
[`LICENSE-whisper.cpp.txt`](LICENSE-whisper.cpp.txt)), compiled into flipfile through the
`whisper-rs` crate (public domain); on Apple silicon it runs on the GPU through Metal.
Sound is decoded by Symphonia (Mozilla Public Licence 2.0, unmodified;
https://github.com/pdeljanov/Symphonia) and, for Opus, by opus1 (BSD-3-Clause).
