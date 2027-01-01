import { invoke } from "@tauri-apps/api/core";
import { ringScale } from "../shared/uiSize";

// The main window is the bare circle until a panel opens beside it: the Ring Workshop,
// or the Photo Editor (set_workshop_window in src-tauri). The sizes it takes are decided
// here and in src/editor/editorWindow.ts.

export type Size = { width: number; height: number };

export const COMPACT_SIZE = 320; // the bare circle, square
export const WORKSHOP_DEFAULT: Size = { width: 940, height: 690 };
export const WORKSHOP_MIN: Size = { width: 720, height: 480 };
export const WORKSHOP_MAX: Size = { width: 1800, height: 1200 };

export type WindowPreset = { id: string; label: string; size: Size; title: string };

/** How a panel's window may be sized: its S / M / L presets and its limits */
export type PanelSizing = { presets: WindowPreset[]; min: Size; max: Size };

export const preset = (id: string, label: string, name: string, size: Size): WindowPreset => ({
  id,
  label,
  size,
  title: `${name} Window (${size.width}×${size.height})`,
});

/** The S / M / L buttons in the Workshop header */
export const WINDOW_PRESETS = [
  preset("compact", "S", "Compact", { width: 820, height: 580 }),
  preset("comfort", "M", "Default", WORKSHOP_DEFAULT),
  preset("large", "L", "Large", { width: 1120, height: 800 }),
];
export const DEFAULT_PRESET = "comfort";
export const WORKSHOP_SIZING: PanelSizing = { presets: WINDOW_PRESETS, min: WORKSHOP_MIN, max: WORKSHOP_MAX };

const clamp = (n: number, min: number, max: number) => Math.round(Math.max(min, Math.min(max, n)));

// Each change waits for the one before it: closing one panel and opening another at
// once (the Workshop, then the Photo Editor) must not interleave their steps
let resizing: Promise<unknown> = Promise.resolve();

/** The square the bare circle's window takes at a scale (Ring Look's Size) */
export const ringBox = (scale = ringScale()) => Math.round(COMPACT_SIZE * scale);

// The room a larger circle adds beside a panel: its stage and the padding left of it
// (main in base.css). Panel sizes (the presets, the grip, the one remembered) are with the
// circle at 100%; the window adds this, and is never lower than the circle.
export const PANEL_RING_SIDE = COMPACT_SIZE - 10;
const panelExtra = (scale: number) => Math.round(PANEL_RING_SIDE * (scale - 1));
const withRing = (size: Size, scale: number): Size => ({
  width: size.width + panelExtra(scale),
  height: Math.max(size.height, ringBox(scale)),
});

/** Hands the panel its own size (it never follows the window, which grows with the circle)
 *  and the size classes that replace window media queries (workshop/styles/responsive.css) */
function showPanelSize({ width, height }: Size) {
  const root = document.documentElement;
  root.style.setProperty("--panel-base-w", `${width}px`);
  root.style.setProperty("--panel-base-h", `${height}px`);
  root.classList.toggle("panel-w-880", width <= 880);
  root.classList.toggle("panel-w-960", width <= 960);
  root.classList.toggle("panel-h-580", height <= 580);
}

type Request = { open: boolean; size: Size; min: Size };
// What the window was last asked for, to ask again when the circle's size changes
let last: Request = { open: false, size: WORKSHOP_DEFAULT, min: WORKSHOP_MIN };

/** One backend call, which keeps the window's top-left corner (and so the circle) in place.
 *  Answers with the window's size, kept within the screen, and the panel's within it. */
const setWindow = (request: Request, scale = ringScale()) => {
  last = request;
  const bare = { width: ringBox(scale), height: ringBox(scale) };
  const size = request.open ? withRing(request.size, scale) : bare;
  const min = request.open ? withRing(request.min, scale) : bare;
  if (request.open) showPanelSize(request.size);
  return invoke<[number, number]>("set_workshop_window", {
    open: request.open,
    width: size.width,
    height: size.height,
    minWidth: min.width,
    minHeight: min.height,
  }).then(([width, height]) => {
    // Smaller than asked: the screen ends there
    const panel = { width: width - panelExtra(scale), height: Math.min(height, request.size.height) };
    if (request.open && (panel.width < request.size.width || panel.height < request.size.height)) showPanelSize(panel);
    return { window: { width, height }, panel };
  });
};

const queue = <T,>(step: () => Promise<T>): Promise<T> => {
  const done = resizing.then(step);
  resizing = done.catch(() => {});
  return done;
};

/** Resizes the window between the bare circle and a panel (the Workshop, the Photo Editor);
 *  resolves once the window has its new size on screen */
export function applyPanelWindow(open: boolean, size: Size = WORKSHOP_DEFAULT, min: Size = WORKSHOP_MIN): Promise<void> {
  return queue(() => setWindow({ open, size, min }).then((got) => settled(got.window.width, got.window.height))).catch(
    () => {}
  );
}

// The backend resizes the window a moment after it answers: wait until the page has the
// new size, and one frame more for it to be drawn (at most SETTLE_LIMIT_MS)
const SETTLE_LIMIT_MS = 250;
function settled(width: number, height: number): Promise<void> {
  const start = performance.now();
  return new Promise((resolve) => {
    const check = () => {
      const there = Math.abs(window.innerWidth - width) <= 2 && Math.abs(window.innerHeight - height) <= 2;
      if (there || performance.now() - start > SETTLE_LIMIT_MS) requestAnimationFrame(() => resolve());
      else requestAnimationFrame(check);
    };
    check();
  });
}

/** Resizes an open panel's window, kept within its limits and the screen; resolves with the
 *  panel size it got (with the circle at 100%, like the size asked for) */
export function resizePanelWindow(width: number, height: number, { min, max }: PanelSizing): Promise<Size> {
  const size = { width: clamp(width, min.width, max.width), height: clamp(height, min.height, max.height) };
  return setWindow({ open: true, size, min }).then((got) => got.panel);
}

/** The panel's size now, as resizePanelWindow takes it */
export const panelSize = (): Size => ({
  width: window.innerWidth - panelExtra(ringScale()),
  height: Math.min(window.innerHeight, last.size.height),
});

// One refit at a time while the Size slider moves: one still waiting takes the newest scale
let refitTarget = 1;
let refitting: Promise<number> | null = null;

/** Fits the window to the circle at `scale`, with any panel at the same size. Resolves
 *  with the scale the window now fits (a newer one if the slider moved on meanwhile). */
export function refitWindow(scale: number): Promise<number> {
  refitTarget = scale;
  refitting ??= queue(() => {
    refitting = null;
    const target = refitTarget;
    return setWindow(last, target)
      .then((got) => settled(got.window.width, got.window.height))
      .then(() => target);
  });
  return refitting;
}
