import { invoke } from "@tauri-apps/api/core";

// Interface size (Size in the Ring Workshop's Ring Look): the circle and its windows drawn
// 100 to 175% as large. The backend zooms each page and sizes the windows
// (src-tauri/src/ui_size.rs), so pages keep laying out in CSS pixels. Only positions that
// come from the OS (dropped files) need converting, with uiZoom().

export const UI_SIZES = [100, 125, 150, 175] as const;
export type UiSize = (typeof UI_SIZES)[number];
export const DEFAULT_UI_SIZE: UiSize = 100;

export const isUiSize = (v: unknown): v is UiSize => UI_SIZES.includes(v as UiSize);

let current: UiSize = DEFAULT_UI_SIZE;

export const uiSize = () => current;

/** Logical (window) pixels per CSS pixel */
export const uiZoom = () => current / 100;

const known = (size: unknown) => (current = isUiSize(size) ? size : DEFAULT_UI_SIZE);

/** The size the backend keeps (it zoomed this page to it before showing the window) */
export const loadUiSize = () => invoke<number>("ui_size_get").then(known);

/** Keeps a new size; the backend zooms every window to it */
export const saveUiSize = (size: UiSize) => invoke<number>("ui_size_set", { size }).then(known);
