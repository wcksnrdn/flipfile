import { invoke } from "@tauri-apps/api/core";

// Ring size (Size in the Ring Workshop's Ring Look): the circle and its labels drawn 80 to
// 200% as large. The circle is scaled in CSS (--ring-scale on the stage) and its window
// grows to fit (workshopWindow.ts); panels beside it keep their own sizes. Hit tests map
// pointer positions back to the 100% ring with toRingPoint (rings/dropTarget.ts).

/** Whole percents (the same limits as src-tauri/src/ui_size.rs) */
export type UiSize = number;
export const UI_SIZE_MIN = 80;
export const UI_SIZE_MAX = 200;
export const DEFAULT_UI_SIZE: UiSize = 100;

export const isUiSize = (v: unknown): v is UiSize =>
  typeof v === "number" && Number.isInteger(v) && v >= UI_SIZE_MIN && v <= UI_SIZE_MAX;

/** Fired on window each time the circle is drawn at a new size (panels' glass follows) */
export const RING_SCALE_EVENT = "ring-scale";

let current: UiSize = DEFAULT_UI_SIZE;

export const uiSize = () => current;

/** How many times its 100% size the circle is drawn */
export const ringScale = () => current / 100;

/** Draws the circle at `size` right away (the stylesheets read --ring-scale) */
export function showUiSize(size: UiSize): UiSize {
  current = isUiSize(size) ? size : DEFAULT_UI_SIZE;
  document.documentElement.style.setProperty("--ring-scale", String(ringScale()));
  window.dispatchEvent(new Event(RING_SCALE_EVENT));
  return current;
}

/** The size the backend keeps (it opened the window at it) */
export const loadUiSize = () => invoke<number>("ui_size_get").then(showUiSize);

/** Keeps a size for the next launch */
export const saveUiSize = (size: UiSize) => invoke<number>("ui_size_set", { size });
