import { useEffect, useRef, useState, type FormEvent } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "../update/update.css";
import "./password.css";

/** Asked for by a conversion: a password to lock an archive with, or to open one */
export type PasswordRequest = {
  /** Each request is new: a wrong password asks again with empty fields */
  id: number;
  mode: "lock" | "open";
  /** The files it is for, shown in the title */
  names: string[];
  /** Why it is asked again ("Wrong password") */
  error?: string;
  submit: (password: string) => void;
};

/** Shortest password the backend takes for a locked archive (src-tauri/src/convert/archive) */
export const MIN_PASSWORD = 4;

const Lock = () => (
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <rect x="5.5" y="10.5" width="13" height="9" rx="2.2" />
    <path d="M8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5" />
  </svg>
);

/** A card over the circle, as the update card: the password never leaves this window
 *  except to the conversion it was asked for */
export default function PasswordDialog({ request, onDone }: { request: PasswordRequest; onDone: () => void }) {
  const [password, setPassword] = useState("");
  const [repeat, setRepeat] = useState("");
  const [visible, setVisible] = useState(false);
  const input = useRef<HTMLInputElement>(null);
  const lock = request.mode === "lock";

  // Files are dropped from another app, so this window doesn't have the keyboard yet
  useEffect(() => {
    getCurrentWindow()
      .setFocus()
      .catch(() => {})
      .finally(() => input.current?.focus());
  }, []);

  const tooShort = lock && password.length < MIN_PASSWORD;
  const mismatch = lock && !visible && repeat !== password;
  const ready = password.length > 0 && !tooShort && !mismatch;
  const hint = request.error
    ? request.error
    : lock && password.length > 0 && tooShort
      ? `At least ${MIN_PASSWORD} characters`
      : lock && repeat.length > 0 && mismatch
        ? "The passwords don't match"
        : lock
          ? "AES-256. Without it, nobody can open the archive, flipfile included."
          : "flipfile doesn't keep it.";

  const submit = (e: FormEvent) => {
    e.preventDefault();
    if (!ready) return;
    request.submit(password);
    onDone();
  };

  const what = request.names.length === 1 ? request.names[0] : `${request.names.length} items`;

  return (
    <div className="update-layer" onClick={onDone}>
      <form
        className="update-card password-card"
        onClick={(e) => e.stopPropagation()}
        onKeyDown={(e) => {
          if (e.key === "Escape") {
            e.stopPropagation();
            onDone();
          }
        }}
        onSubmit={submit}
        role="dialog"
        aria-modal="true"
        aria-labelledby="password-title"
      >
        <div className="update-card-head">
          <div className="update-badge password-badge">
            <Lock />
          </div>
          <div className="update-card-titles">
            <h3 id="password-title">{lock ? "Lock with a password" : "Password needed"}</h3>
            <span title={request.names.join("\n")}>{what}</span>
          </div>
        </div>

        <div className="password-fields">
          <div className="password-row">
            <input
              ref={input}
              type={visible ? "text" : "password"}
              placeholder="Password"
              autoComplete={lock ? "new-password" : "current-password"}
              spellCheck={false}
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              aria-invalid={!!request.error}
            />
            <button
              type="button"
              className="password-eye"
              onClick={() => setVisible((v) => !v)}
              aria-label={visible ? "Hide password" : "Show password"}
              title={visible ? "Hide" : "Show"}
            >
              {visible ? "Hide" : "Show"}
            </button>
          </div>
          {lock && !visible && (
            <input
              type="password"
              placeholder="Repeat password"
              autoComplete="new-password"
              spellCheck={false}
              value={repeat}
              onChange={(e) => setRepeat(e.target.value)}
            />
          )}
          <p className={`password-hint ${request.error || (lock && (mismatch || tooShort) && password) ? "err" : ""}`}>{hint}</p>
        </div>

        <div className="update-actions">
          <button type="submit" className="update-button primary" disabled={!ready}>
            {lock ? "Lock" : "Open"}
          </button>
          <button type="button" className="update-button" onClick={onDone}>
            Cancel
          </button>
        </div>
      </form>
    </div>
  );
}
