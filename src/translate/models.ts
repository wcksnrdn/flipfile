/** One translation model, as the backend reports it (src-tauri/src/translate/models.rs) */
export type ModelStatus = {
  id: string;
  name: string;
  size: number;
  state: "missing" | "downloading" | "ready";
  /** Bytes downloaded so far; kept when a download is stopped */
  done: number;
  error: string | null;
  /** Whether this computer has the memory for it */
  fits: boolean;
  /** The memory it needs, in GB */
  memory: number;
};

export type Language = { code: string; name: string; own: string };

/** What the Workshop offers besides the models, and what is chosen */
export type Choices = { languages: Language[]; language: string; model: string };

/** The computer's language, as the backend calls it: "id-ID" is "id", "fil-PH" is "tl" */
export function systemLanguage(tag: string) {
  const code = tag.toLowerCase().split(/[-_]/)[0];
  return { in: "id", fil: "tl" }[code] ?? code;
}

/** "Bahasa Indonesia (Indonesian)"; once when both are the same */
export const languageLabel = ({ name, own }: Language) => (name === own ? name : `${own} (${name})`);

// The language a drop on Translate makes, for the circle's text (core text is worked out
// far from React's state, like the ring's: see workshop.ts)
let target: string | null = null;
export const translateTarget = () => target;
export const setTranslateTarget = (name: string | null) => {
  target = name;
};

/** What each model is for, under its name in the Workshop */
export const MODEL_INFO: Record<string, string> = {
  fast: "The quickest, a few seconds a page. Good for getting the gist and for simple documents.",
  accurate: "Takes about three times as long, with better wording. For documents you share.",
};

/** Download sizes the way app stores show them: 1.3 GB, 340 MB */
export const sizeLabel = (bytes: number) =>
  bytes >= 1e9 ? `${(bytes / 1e9).toFixed(1)} GB` : `${Math.round(bytes / 1e6)} MB`;

/** Whole percent; 100 only once everything is there */
export const percent = (done: number, size: number) => (size > 0 ? Math.min(100, Math.floor((done / size) * 100)) : 0);

/** The model to suggest: the accurate one where it fits */
export const suggested = (models: ModelStatus[]) =>
  (models.find((m) => m.id === "accurate" && m.fits) ?? models.find((m) => m.id === "fast"))?.id;

export type Speed = { at: number; done: number; rate: number };

/** Bytes a second, smoothed over the last few seconds so the time left doesn't jump about */
export function nextSpeed(prev: Speed | undefined, done: number, now: number): Speed {
  if (!prev || done < prev.done) return { at: now, done, rate: 0 };
  const seconds = (now - prev.at) / 1000;
  if (seconds < 0.5) return prev;
  const current = (done - prev.done) / seconds;
  return { at: now, done, rate: prev.rate === 0 ? current : prev.rate * 0.8 + current * 0.2 };
}

/** "3 min left"; nothing until the speed is known */
export function timeLeft(size: number, done: number, rate: number): string | null {
  if (rate <= 0 || done >= size) return null;
  const seconds = (size - done) / rate;
  if (seconds < 60) return "less than a minute left";
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return `${minutes} min left`;
  const hours = Math.floor(minutes / 60);
  return `${hours} h ${minutes % 60} min left`;
}
