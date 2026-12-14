import { useEffect, useRef, useState, type FormEvent } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { strengthOf } from "./strength";
import "./password.css";

/** Asked for by a conversion: a password to lock an archive with, or to open one; or
 *  words to stamp ("text": a PDF's watermark) */
export type PasswordRequest = {
  /** Each request is new: a wrong password asks again with empty fields */
  id: number;
  mode: "lock" | "open" | "text";
  /** The files it is for, shown under the title */
  names: string[];
  /** Why it is asked again ("Wrong password") */
  error?: string;
  submit: (password: string) => void;
};

/** Shortest password the backend takes for a locked archive (src-tauri/src/convert/archive) */
export const MIN_PASSWORD = 4;
/** Longest watermark the backend takes (src-tauri/src/convert/pdf_marks.rs) */
export const MAX_WATERMARK = 40;
const WATERMARK = "CONFIDENTIAL";

/** Radius of the strength arc, just inside the edge of the 300 px disc */
const ARC_R = 146;
const ARC_LENGTH = 2 * Math.PI * ARC_R;

/** The shackle shuts as the archive is locked, and lifts as one is opened */
const Lock = ({ shut }: { shut: boolean }) => (
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path className={`pw-shackle ${shut ? "shut" : ""}`} d="M8.5 11V8a3.5 3.5 0 0 1 7 0v3" />
    <rect x="5.5" y="11" width="13" height="9" rx="2.4" />
    <circle cx="12" cy="15.5" r="1.2" className="pw-keyhole" />
  </svg>
);

/** Words to stamp */
const Letters = () => (
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M6 7V5.5h12V7M12 5.5v13M9.5 18.5h5" />
  </svg>
);

const Eye = ({ off }: { off: boolean }) => (
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M2.5 12s3.5-6.5 9.5-6.5 9.5 6.5 9.5 6.5-3.5 6.5-9.5 6.5S2.5 12 2.5 12Z" />
    <circle cx="12" cy="12" r="2.8" />
    {off && <path d="M4 4l16 16" />}
  </svg>
);

const Arrow = () => (
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M5 12h13M13 6.5l5.5 5.5-5.5 5.5" />
  </svg>
);

type Leaving = "" | "cancel" | "done";

/** A round card over the circle, its own size: the password never leaves this window
 *  except to the conversion it was asked for. Locking asks for it twice, in two steps,
 *  unless it is shown in clear. */
export default function PasswordDialog({ request, onDone }: { request: PasswordRequest; onDone: () => void }) {
  const lock = request.mode === "lock";
  const words = request.mode === "text";
  const [step, setStep] = useState<"first" | "again">("first");
  const [password, setPassword] = useState(words ? WATERMARK : "");
  const [repeat, setRepeat] = useState("");
  const [visible, setVisible] = useState(false);
  const [problem, setProblem] = useState(request.error ?? "");
  // Bumped to replay the shake on every refused submit
  const [shakes, setShakes] = useState(request.error ? 1 : 0);
  const [leaving, setLeaving] = useState<Leaving>("");
  const input = useRef<HTMLInputElement>(null);
  const timer = useRef<number | undefined>(undefined);

  // Files are dropped from another app, so this window doesn't have the keyboard yet
  useEffect(() => {
    getCurrentWindow()
      .setFocus()
      .catch(() => {})
      .finally(() => {
        input.current?.focus();
        // The suggested words, ready to be typed over
        if (words) input.current?.select();
      });
    return () => window.clearTimeout(timer.current);
  }, [words]);

  useEffect(() => input.current?.focus(), [step]);

  const again = step === "again";
  const value = again ? repeat : password;
  const strength = lock ? strengthOf(password) : null;

  const refuse = (why: string) => {
    setProblem(why);
    setShakes((n) => n + 1);
    input.current?.focus();
  };

  // Plays the way out, then hands over: the shackle moves first when it was a success
  const leave = (how: Exclude<Leaving, "">) => {
    if (leaving) return;
    setLeaving(how);
    timer.current = window.setTimeout(
      () => {
        if (how === "done") request.submit(words ? password.trim() : password);
        onDone();
      },
      how === "done" ? 520 : 200,
    );
  };

  const submit = (e: FormEvent) => {
    e.preventDefault();
    if (leaving || value.trim().length === 0) return;
    if (!lock) return leave("done");
    if (!again) {
      if (password.length < MIN_PASSWORD) return refuse(`Use at least ${MIN_PASSWORD} characters`);
      // Shown in clear, it has been read already: no need to type it twice
      if (visible) return leave("done");
      setProblem("");
      return setStep("again");
    }
    if (repeat === password) return leave("done");
    setRepeat("");
    refuse("That didn't match. Type it once more.");
  };

  const back = () => {
    if (again) {
      setStep("first");
      setRepeat("");
      setProblem("");
    } else {
      leave("cancel");
    }
  };

  const title = words ? "Watermark" : !lock ? "Password needed" : again ? "Type it again" : "Lock with a password";
  const what = request.names.length === 1 ? request.names[0] : `${request.names.length} items`;
  const hint = problem
    ? problem
    : words
      ? "Across the middle of every page, light grey."
      : !lock
      ? "flipfile doesn't keep it."
      : again
        ? "To be sure it's the one you meant."
        : strength?.label
          ? `${strength.label} · AES-256`
          : "Nobody can open the archive without it, flipfile included.";
  const shut = lock ? leaving === "done" : leaving !== "done";
  const type = words || visible ? "text" : "password";

  return (
    <div className="pw-layer" onClick={() => leave("cancel")}>
      <form
        className={`pw-disc ${leaving}`}
        onClick={(e) => e.stopPropagation()}
        onKeyDown={(e) => {
          if (e.key === "Escape") {
            e.stopPropagation();
            leave("cancel");
          }
        }}
        onSubmit={submit}
        role="dialog"
        aria-modal="true"
        aria-labelledby="pw-title"
        aria-describedby="pw-hint"
      >
        {strength && (
          <svg className="pw-arc" viewBox="0 0 300 300" aria-hidden="true">
            <circle className="pw-arc-track" cx="150" cy="150" r={ARC_R} />
            <circle
              className={`pw-arc-fill ${strength.label.toLowerCase().replace(" ", "-")}`}
              cx="150"
              cy="150"
              r={ARC_R}
              strokeDasharray={ARC_LENGTH}
              strokeDashoffset={ARC_LENGTH * (1 - strength.fill)}
            />
          </svg>
        )}

        <div className="pw-lock">{words ? <Letters /> : <Lock shut={shut} />}</div>

        <div className="pw-titles">
          <h3 id="pw-title" key={title}>
            {title}
          </h3>
          <span title={request.names.join("\n")}>{what}</span>
        </div>

        <div className={`pw-field ${shakes ? "shake" : ""}`} key={shakes}>
          <input
            ref={input}
            type={type}
            placeholder={words ? WATERMARK : again ? "Same password" : "Password"}
            aria-label={words ? "Watermark words" : again ? "Repeat the password" : "Password"}
            autoComplete={words ? "off" : lock ? "new-password" : "current-password"}
            maxLength={words ? MAX_WATERMARK : undefined}
            spellCheck={false}
            value={value}
            onChange={(e) => {
              (again ? setRepeat : setPassword)(e.target.value);
              if (problem) setProblem("");
            }}
            aria-invalid={!!problem}
          />
          {!words && (
            <button
              type="button"
              className="pw-eye"
              onClick={() => {
                setVisible((v) => !v);
                input.current?.focus();
              }}
              aria-label={visible ? "Hide password" : "Show password"}
              aria-pressed={visible}
              title={visible ? "Hide" : "Show"}
            >
              <Eye off={visible} />
            </button>
          )}
          <button
            type="submit"
            className="pw-go"
            disabled={value.trim().length === 0}
            aria-label={words ? "Stamp" : !lock ? "Open" : again || visible ? "Lock" : "Next"}
          >
            <Arrow />
          </button>
        </div>

        <p id="pw-hint" className={`pw-hint ${problem ? "err" : ""}`} aria-live="polite">
          {hint}
        </p>

        {lock && (
          <div className="pw-steps" aria-hidden="true">
            <i className="on" />
            <i className={again ? "on" : ""} />
          </div>
        )}

        <button type="button" className="pw-text" onClick={back}>
          {again ? "Back" : "Cancel"}
        </button>
      </form>
    </div>
  );
}
