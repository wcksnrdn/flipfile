import { invoke } from "@tauri-apps/api/core";

// Interface size (Size in the Ring Workshop's Ring Look): the circle and its windows drawn
// 80 to 200% as large. The backend zooms each page and sizes the windows
// (src-tauri/src/ui_size.rs), so pages keep laying out in CSS pixels. Only positions that
// come from the OS (dropped files) need converting, with uiZoom().

/** Percent, in steps of UI_SIZE_STEP (the same limits as ui_size.rs) */
export type UiSize = number;
export const UI_SIZE_MIN = 80;
export const UI_SIZE_MAX = 200;
export const UI_SIZE_STEP = 5;
export const DEFAULT_UI_SIZE: UiSize = 100;

export const isUiSize = (v: unknown): v is UiSize =>
  typeof v === "number" && Number.isInteger(v) && v >= UI_SIZE_MIN && v <= UI_SIZE_MAX && v % UI_SIZE_STEP === 0;

let current: UiSize = DEFAULT_UI_SIZE;

export const uiSize = () => current;

/** Logical (window) pixels per CSS pixel */
export const uiZoom = () => current / 100;

const known = (size: unknown) => (current = isUiSize(size) ? size : DEFAULT_UI_SIZE);

/** The size the backend keeps (it zoomed this page to it before showing the window) */
export const loadUiSize = () => invoke<number>("ui_size_get").then(known);

/** Keeps a new size; the backend zooms every window to it */
export const saveUiSize = (size: UiSize) => invoke<number>("ui_size_set", { size }).then(known);
