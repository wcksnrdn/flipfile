import { COMPRESS_LEVELS, labelOf } from "../../rings/dropTarget";
import { compressToast, failureToast, formatBytes, type ToastData } from "../../toast/toast";
import { OFFICE_FILE, SAME_FORMAT, STATUS_CLEAR_MS } from "./constants";
import type { BatchResult, Progress, Status } from "./types";
import { plural } from "./utils";

// Pure descriptions of a conversion batch: what the circle says while it runs, how its
// progress reads, and what the circle and the bubble beside it say once it is done.

type BatchJob = { paths: string[]; format: string; preset: string | null };

const labelsOf = ({ format, preset }: BatchJob) => {
  const same = format === SAME_FORMAT;
  const presetLabel = preset && !same ? ` · ${labelOf(preset)}` : "";
  const label = same ? (labelOf(preset ?? "") ?? "Done") : (labelOf(format) ?? format.toUpperCase()) + presetLabel;
  return { same, presetLabel, label };
};

// The Files room (src-tauri/src/convert/archive)
export const LOCK_FORMATS = ["zip-lock", "7z-lock"];
export const ARCHIVE_FORMATS = ["zip", "7z", "tar", "tar-gz", "tar-xz", "tar-zst", "tar-bz2", "cbz", ...LOCK_FORMATS];
export const EXTRACT = "extract";
const FONT_FORMATS = ["font-desktop", "woff", "woff2", "eot"];
const ARCHIVE_FILE =
  /\.(zip|zipx|7z|tar|tgz|taz|gz|gzip|tbz2?|tb2|bz2|bzip2|txz|xz|tzst|zstd?|lz|tlz|rar|cab|iso|xar|cpio|lha|lzh|deb|z|cbz|cbr|cb7|cbt)$/i;

// Subtitle files dropped on Transcribe are converted, not listened to
const SUBTITLE_FILE = /\.(srt|vtt|webvtt|ass|ssa|lrc|sbv|ttml|dfxp|smi|sami|sub)$/i;

// What the circle says while a batch runs: the first rule that matches, else "Converting"
const VERBS: { when: (job: BatchJob) => boolean; verb: string }[] = [
  { when: ({ format }) => format === EXTRACT, verb: "Extracting" },
  { when: ({ format }) => LOCK_FORMATS.includes(format), verb: "Locking" },
  { when: ({ format }) => ARCHIVE_FORMATS.includes(format), verb: "Packing" },
  { when: ({ format }) => format.startsWith("up-"), verb: "Upscaling" },
  { when: ({ format }) => format === "pdf-ocr", verb: "Reading" },
  { when: ({ format }) => format === "pdf-numbers" || format === "pdf-watermark", verb: "Stamping" },
  { when: ({ format }) => format === "colorize", verb: "Colorizing" },
  { when: ({ format, paths }) => format.startsWith("tr-") && !paths.every((p) => SUBTITLE_FILE.test(p)), verb: "Listening" },
  { when: ({ format }) => COMPRESS_LEVELS.includes(format), verb: "Compressing" },
];

const verbOf = (job: BatchJob) => VERBS.find((rule) => rule.when(job))?.verb ?? "Converting";

// Video conversions run ffmpeg or avconvert, which Esc stops (src-tauri/src/convert/process.rs)
const VIDEO_FORMATS = ["mp4", "mov", "webm", "mkv", "avi", "flv"];
const stoppable = ({ format }: BatchJob) => VIDEO_FORMATS.includes(format) || format.startsWith("vid-");

/** A file a cancelled batch stopped or skipped (`"clip.mov": cancelled`) */
const isCancelled = (error: string) => error.endsWith(": cancelled");

/** What a Files room drop made: "6 files → ZIP · 42 MB → 1.8 MB", "Extracted · 6 files" */
function archiveDone(job: BatchJob, result: BatchResult, label: string): string | null {
  const { paths, format } = job;
  const { outputs, bytes_before, bytes_after, note } = result;
  if (format === EXTRACT) {
    return note ? `Extracted · ${note}` : `${plural(outputs.length, "archive")} extracted`;
  }
  if (!ARCHIVE_FORMATS.includes(format)) return null;
  const sizes = bytes_before > 0 ? ` · ${formatBytes(bytes_before)} → ${formatBytes(bytes_after)}` : "";
  // Archives dropped on another archive format were converted, one result each
  const converted = paths.every((p) => ARCHIVE_FILE.test(p)) && outputs.length === paths.length;
  if (converted) return `${plural(outputs.length, "archive")} → ${label}${sizes}`;
  return `${note ?? plural(paths.length, "item")} → ${label}${sizes}`;
}

export function batchStartStatus(job: BatchJob): Status {
  const many = job.paths.length > 1;
  return {
    title: many ? `0/${job.paths.length}` : verbOf(job),
    hint: `→ ${labelsOf(job).label}${stoppable(job) ? " · Esc to cancel" : ""}`,
    tone: "busy",
    progress: many ? 0 : undefined,
  };
}

/** Folds one progress report into a running batch's status */
export function batchProgressStatus(s: Status | null, { done, total, unit }: Progress, many: boolean): Status | null {
  if (s?.tone !== "busy") return s;
  // A single PDF reports its pages, a single upscale its steps; several files report files
  if (unit === "page" && total > 1) return { ...s, title: `Page ${done}/${total}`, progress: done / total };
  if (unit === "step" && total > 0) return { ...s, title: `${Math.floor((done / total) * 100)}%`, progress: done / total };
  if (unit === "file" && many) return { ...s, title: `${done}/${total}`, progress: done / total };
  return s;
}

export type BatchReport = {
  status: Status;
  clearAfterMs: number;
  // The bubble beside the circle: what failed and why, or what a compression gained and cost
  toast: ToastData | null;
};

export function batchReport(job: BatchJob, result: BatchResult): BatchReport {
  const { paths, format, preset } = job;
  const { outputs, errors, pages, bytes_before, bytes_after, note } = result;
  const { same, presetLabel, label } = labelsOf(job);
  const many = paths.length > 1;

  // Stopped with Esc: what finished before stays, and only real failures get the bubble
  if (errors.some(isCancelled)) {
    const failed = errors.filter((e) => !isCancelled(e));
    return {
      status: {
        title: "Cancelled",
        hint: outputs.length > 0 ? `${plural(outputs.length, "file")} done · click to show` : `→ ${label}`,
        tone: "err",
        outputs,
      },
      clearAfterMs: outputs.length > 0 ? STATUS_CLEAR_MS.result : STATUS_CLEAR_MS.failure,
      toast: failed.length > 0 ? failureToast(failed, paths.length, outputs) : null,
    };
  }

  const merged = format === "pdf" && many && outputs.length === 1;
  const mergedGif = format === "gif-anim" && outputs.length === 1;
  const mergedSlides =
    format === "pptx" && many && outputs.length === 1 && paths.every((p) => !OFFICE_FILE.test(p) && !/\.pdf$/i.test(p));
  // Resizing/compressing in place: the size change is what the user wants to see
  const sizes = (same || preset === "compress" || format.startsWith("cmp-") || format === "vid-compress") && bytes_before > 0;
  // A compress level: the sizes and the saving, and a format change if there was one
  const level = COMPRESS_LEVELS.includes(format) && bytes_before > 0;
  const formatChange = note?.match(/^[A-Z0-9]+ → [A-Z0-9]+/)?.[0];
  const succeeded = paths.length - errors.length;

  const formatDone = level
    ? bytes_after >= bytes_before
      ? `Already compact · ${formatBytes(bytes_before)}`
      : `${formatBytes(bytes_before)} → ${formatBytes(bytes_after)} · −${Math.round((1 - bytes_after / bytes_before) * 100)}%${formatChange ? ` · ${formatChange}` : ""}`
    : sizes
      ? `${note ? `${note} · ` : bytes_after >= bytes_before ? "Already compact · " : ""}${formatBytes(bytes_before)} → ${formatBytes(bytes_after)}`
      : merged
        ? paths.some((p) => /\.pdf$/i.test(p)) && pages > 0
          ? `${plural(succeeded, "file")} → 1 PDF · ${plural(pages, "page")}${presetLabel}`
          : `${plural(succeeded, "image")} → 1 PDF${presetLabel}`
        : mergedGif
          ? `${plural(succeeded, "image")} → GIF${presetLabel}`
          : mergedSlides
            ? `${plural(succeeded, "image")} → 1 presentation`
            : pages > 0 // PDF pages rendered to images (multi-page PDFs give a folder each)
              ? `${plural(pages, "page")} → ${label}`
              : `${plural(outputs.length, "file")} → ${label}`;
  const done = archiveDone(job, result, label) ?? formatDone;

  // A note (e.g. which Word engine was used) is shown unless it is already part of `done`
  const archive = format === EXTRACT || ARCHIVE_FORMATS.includes(format);
  // Fonts: the sizes say more than "TTF → WOFF2" next to "→ WOFF2"
  if (FONT_FORMATS.includes(format) && bytes_before > 0 && outputs.length === 1 && errors.length === 0) {
    return {
      status: { title: "✓ Done", hint: `${note ?? label} · ${formatBytes(bytes_before)} → ${formatBytes(bytes_after)} · click to show`, tone: "ok", outputs },
      clearAfterMs: STATUS_CLEAR_MS.result,
      toast: null,
    };
  }
  const extra = note && !sizes && !archive ? ` · ${note}` : "";
  const status: Status =
    errors.length === 0
      ? { title: "✓ Done", hint: `${done}${extra} · click to show`, tone: "ok", outputs }
      : {
          title: outputs.length > 0 ? `${succeeded} done, ${errors.length} failed` : "Failed",
          hint: errors[0],
          tone: "err",
          outputs,
        };

  const compressing =
    COMPRESS_LEVELS.includes(format) ||
    format.startsWith("cmp-") ||
    format === "vid-compress" ||
    (same && (preset === "compress" || !!preset));

  let toast: ToastData | null = null;
  if (errors.length > 0) {
    toast = failureToast(errors, paths.length, outputs);
  } else if (compressing && bytes_before > 0) {
    const title = COMPRESS_LEVELS.includes(format)
      ? `Compressed · ${labelOf(format)?.replace("Compress · ", "")}`
      : same
        ? (labelOf(preset ?? "") ?? "Resized")
        : (labelOf(format) ?? "Compressed");
    toast = compressToast({ title, format, before: bytes_before, after: bytes_after, note, files: outputs.length, outputs });
  }

  return {
    status,
    clearAfterMs: outputs.length > 0 ? STATUS_CLEAR_MS.result : STATUS_CLEAR_MS.failure,
    toast,
  };
}

/** A batch that never reached the backend (the command itself threw) */
export const failedBatch = (error: unknown): BatchResult => ({
  outputs: [],
  errors: [String(error)],
  pages: 0,
  bytes_before: 0,
  bytes_after: 0,
  note: null,
});
