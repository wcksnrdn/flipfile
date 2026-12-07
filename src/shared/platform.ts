// Which desktop this runs on, from the user agent (avoids pulling in @tauri-apps/plugin-os
// for a few checks). Every platform-specific choice in the UI starts here.

export const IS_MAC = /Mac/i.test(navigator.userAgent);
export const IS_WINDOWS = /Windows/i.test(navigator.userAgent);

/** "This Mac" / "this PC" / "this computer", for where on-device work happens */
export const DEVICE_NAME = IS_MAC ? "Mac" : IS_WINDOWS ? "PC" : "computer";

/**
 * A keyboard shortcut written the way `mac` (or every other system) writes it:
 * "⌘," and "⇧⌘Z" on a Mac, "Ctrl+," and "Ctrl+Shift+Z" on Windows and Linux.
 */
export const formatShortcut = (key: string, mac: boolean, { shift = false } = {}) =>
  mac ? `${shift ? "⇧" : ""}⌘${key}` : `Ctrl+${shift ? "Shift+" : ""}${key}`;

/** A Cmd/Ctrl keyboard shortcut as this computer writes it (for tooltips and hints) */
export const shortcut = (key: string, options?: { shift?: boolean }) => formatShortcut(key, IS_MAC, options);

/** Redo: ⇧⌘Z on a Mac, Ctrl+Y on Windows and Linux (Ctrl+Shift+Z works there too) */
export const REDO_SHORTCUT = IS_MAC ? shortcut("Z", { shift: true }) : shortcut("Y");

/** The label for revealing a file in the system file manager */
export const SHOW_IN_FILE_MANAGER = IS_MAC ? "Show in Finder" : IS_WINDOWS ? "Show in Explorer" : "Show";
