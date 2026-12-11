import { Channel, invoke } from "@tauri-apps/api/core";
import { failureToast, type ToastData } from "../../toast/toast";
import { AI_SUMMARY } from "../../workshop/workshop";
import type { PasswordRequest } from "../../password/PasswordDialog";
import {
  ARCHIVE_FORMATS,
  EXTRACT,
  LOCK_FORMATS,
  batchProgressStatus,
  batchReport,
  batchStartStatus,
  failedBatch,
} from "../lib/batchReport";
import { STATUS_CLEAR_MS } from "../lib/constants";
import type { BatchResult, Execute, Progress } from "../lib/types";
import type { StatusActions } from "./useStatus";

// The notification bubble beside the circle (src-tauri/src/toast.rs)
const showBubble = (toast: ToastData) => invoke("toast_show", { toast }).catch(() => {});

/** Office > PDF Tools > Watermark: its words are asked for (src-tauri/src/convert/pdf_marks.rs) */
const WATERMARK = "pdf-watermark";

// What the backend says about an archive that needs a password (src-tauri/src/convert/archive)
const LOCKED = "is password-protected";
const WRONG = "wrong password";

const nameOf = (path: string) => path.split(/[\\/]/).pop() ?? path;
let requests = 0;

/** Runs conversions and AI summaries on the backend, reporting on the circle and the bubble.
 *  `askPassword` shows the password card: for locking an archive, or opening a locked one;
 *  and the same card for a watermark's words. */
export function useConversion(status: StatusActions, askPassword: (request: PasswordRequest) => void) {
  const runBatch = async (paths: string[], format: string, toDownloads: boolean, preset: string | null, password?: string, text?: string) => {
    const job = { paths, format, preset };
    status.show(batchStartStatus(job));

    const many = paths.length > 1;
    const onProgress = new Channel<Progress>();
    onProgress.onmessage = (p) => status.update((s) => batchProgressStatus(s, p, many));

    let result: BatchResult;
    try {
      result = await invoke<BatchResult>("convert_batch", {
        paths,
        format,
        onProgress,
        toDownloads,
        preset,
        password: password ?? null,
        text: text ?? null,
      });
    } catch (e) {
      result = failedBatch(e);
    }

    // Archives that need a password: asked for, then tried again (the others are done)
    const archive = format === EXTRACT || (ARCHIVE_FORMATS.includes(format) && !LOCK_FORMATS.includes(format));
    const locked = archive
      ? paths.filter((p) => result.errors.some((e) => e.includes(`"${nameOf(p)}"`) && (e.includes(LOCKED) || e.includes(WRONG))))
      : [];
    if (locked.length > 0) {
      status.show({ title: "Password", hint: `needed for ${locked.length === 1 ? nameOf(locked[0]) : `${locked.length} archives`}`, tone: "err" });
      askPassword({
        id: ++requests,
        mode: "open",
        names: locked.map(nameOf),
        error: password !== undefined ? "Wrong password. Try again." : undefined,
        submit: (next) => runBatch(locked, format, toDownloads, preset, next),
      });
      return;
    }

    const report = batchReport(job, result);
    status.show(report.status, report.clearAfterMs);
    if (report.toast) showBubble(report.toast);
  };

  // Summary opens the panel beside the circle; its progress arrives as summary-progress
  const summarize = (paths: string[], toDownloads: boolean) => {
    status.show({ title: "Reading", hint: "Apple Intelligence", tone: "busy", ai: true });
    invoke("summarize", { paths, toDownloads }).catch((e) => {
      status.show({ title: "Failed", hint: String(e), tone: "err" }, STATUS_CLEAR_MS.failure);
      showBubble(failureToast([String(e)], paths.length, []));
    });
  };

  const execute: Execute = (paths, format, toDownloads, preset) => {
    if (format === AI_SUMMARY) return summarize(paths, toDownloads);
    // A locked archive needs its password first
    if (LOCK_FORMATS.includes(format)) {
      return askPassword({
        id: ++requests,
        mode: "lock",
        names: paths.map(nameOf),
        submit: (password) => runBatch(paths, format, toDownloads, preset, password),
      });
    }
    // A watermark's words first
    if (format === WATERMARK) {
      return askPassword({
        id: ++requests,
        mode: "text",
        names: paths.map(nameOf),
        submit: (text) => runBatch(paths, format, toDownloads, preset, undefined, text),
      });
    }
    runBatch(paths, format, toDownloads, preset);
  };

  return execute;
}
