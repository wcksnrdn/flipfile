import { useMemo, useState } from "react";
import type { Update } from "@tauri-apps/plugin-updater";
import { megabytes, parseNotes, type Inline } from "./releaseNotes";
import { installUpdate, type UpdateState } from "./updater";
import "./update.css";

interface UpdateDialogProps {
  update: Update | null;
  state: UpdateState;
  toastMessage: string | null;
  onDismiss: () => void;
  onInstallStart: () => void;
  onProgress: (downloaded: number, total?: number) => void;
  onError: (msg: string) => void;
}

const UpArrow = () => (
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M12 18V6.5M6.5 12 12 6.5l5.5 5.5" />
  </svg>
);

const Download = () => (
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M12 5v10M7.5 10.5 12 15l4.5-4.5M6 19h12" />
  </svg>
);

const Check = () => (
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="m6 12.5 4 4 8-9" />
  </svg>
);

export default function UpdateDialog({
  update,
  state,
  toastMessage,
  onDismiss,
  onInstallStart,
  onProgress,
  onError,
}: UpdateDialogProps) {
  const [installing, setInstalling] = useState(false);
  // The parent records each progress report in `state` (onProgress)
  const downloadProgress = state.status === "downloading" ? { downloaded: state.progress, total: state.total } : null;

  const handleInstall = async () => {
    if (!update) return;
    setInstalling(true);
    onInstallStart();
    try {
      await installUpdate(update, onProgress);
    } catch (err) {
      console.error("Installation failed:", err);
      setInstalling(false);
      onError(err instanceof Error ? err.message : String(err));
    }
  };

  // Checking, and its outcome when there is nothing to install, are a small pill under
  // the circle: nothing covers the window or darkens its transparent corners
  if (!update && state.status === "checking") {
    return (
      <div className="update-toast" role="status">
        <span className="update-spinner" aria-hidden="true" />
        <span className="update-toast-text">Checking for updates…</span>
      </div>
    );
  }
  if (toastMessage && !update) {
    const ok = /up to date/i.test(toastMessage);
    return (
      <div className="update-toast" role="status">
        <span className={`update-toast-icon ${ok ? "ok" : "err"}`} aria-hidden="true">
          {ok ? <Check /> : "!"}
        </span>
        <span className="update-toast-text">{toastMessage}</span>
      </div>
    );
  }

  if (!update) {
    return null;
  }

  const total = downloadProgress?.total ?? 0;
  const downloaded = downloadProgress?.downloaded ?? 0;
  const percent = total > 0 ? Math.min(100, Math.round((downloaded / total) * 100)) : null;
  // Before the first bytes, while they come (with the size when it is known), then the rest
  const progressText = !downloadProgress
    ? "Starting the download…"
    : percent === null
      ? `${megabytes(downloaded)} downloaded`
      : percent < 100
        ? `${megabytes(downloaded)} of ${megabytes(total)} · ${percent}%`
        : "Installing and restarting…";

  return (
    // A clear layer: clicking beside the card dismisses it, without dimming anything
    <div className="update-layer" onClick={installing ? undefined : onDismiss}>
      <div
        className="update-card"
        onClick={(e) => e.stopPropagation()}
        role="dialog"
        aria-modal="true"
        aria-labelledby="update-title"
      >
        <div className="update-card-head">
          <div className={`update-badge ${installing ? "busy" : ""}`}>
            <UpArrow />
          </div>
          <div className="update-card-titles">
            <h3 id="update-title">{installing ? "Updating flipfile" : "Update available"}</h3>
            <span className="update-versions">
              <span className="update-version old">v{update.currentVersion}</span>
              <span className="update-version-arrow" aria-label="to">
                →
              </span>
              <span className="update-version new">v{update.version}</span>
            </span>
          </div>
        </div>

        {!installing && <ReleaseNotes body={update.body} />}

        {installing && (
          <div className="update-progress" role="status">
            <div className="update-progress-track">
              <div
                className={`update-progress-fill ${percent === null ? "indeterminate" : ""}`}
                style={percent !== null ? { width: `${percent}%` } : undefined}
              />
            </div>
            <span>{progressText}</span>
          </div>
        )}

        {!installing && (
          <div className="update-footer">
            <div className="update-actions">
              <button type="button" className="update-button primary" onClick={handleInstall}>
                <Download />
                Update now
              </button>
              <button type="button" className="update-button" onClick={onDismiss}>
                Later
              </button>
            </div>
            <span className="update-hint">flipfile restarts when it is done.</span>
          </div>
        )}
      </div>
    </div>
  );
}

function InlineText({ parts }: { parts: Inline[] }) {
  return (
    <>
      {parts.map((p, i) =>
        p.code ? <code key={i}>{p.text}</code> : p.bold ? <strong key={i}>{p.text}</strong> : <span key={i}>{p.text}</span>
      )}
    </>
  );
}

/** What's new: the release's sections and points, scrolling within the card */
function ReleaseNotes({ body }: { body?: string }) {
  const blocks = useMemo(() => parseNotes(body), [body]);
  if (!blocks.length) return null;
  return (
    <div className="update-notes" aria-label="What's new">
      <div className="update-notes-title">What's new</div>
      {blocks.map((b, i) =>
        b.kind === "heading" ? (
          <div key={i} className="update-notes-heading">
            {b.text}
          </div>
        ) : b.kind === "item" ? (
          <div key={i} className="update-notes-item">
            <InlineText parts={b.parts} />
          </div>
        ) : (
          <p key={i}>
            <InlineText parts={b.parts} />
          </p>
        )
      )}
    </div>
  );
}
