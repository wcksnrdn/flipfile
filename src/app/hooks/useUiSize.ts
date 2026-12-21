import { useEffect, useRef, useState } from "react";
import { loadUiSize, saveUiSize, showUiSize, uiSize, type UiSize } from "../../shared/uiSize";
import { refitWindow } from "../../workshop/workshopWindow";

// The size is kept once the slider has rested this long, not on every step
const SAVE_DELAY_MS = 400;

/**
 * The circle's size (Ring Workshop), drawn as the slider moves and kept by the backend.
 * The window changes a moment after it is asked to, so the circle never outgrows it:
 * growing, the window grows first and the circle follows; shrinking, the circle shrinks
 * first. (The window is transparent, so being briefly larger shows nothing.)
 * `onShown` runs each time the circle is drawn at a new size (the glass disc follows).
 */
export function useUiSize(onShown: () => void) {
  const [size, setSize] = useState<UiSize>(uiSize);
  const wanted = useRef<UiSize>(size);
  const saveTimer = useRef<number | undefined>(undefined);

  useEffect(() => {
    loadUiSize()
      .then((loaded) => {
        wanted.current = loaded;
        setSize(loaded);
      })
      .catch(() => {});
    return () => window.clearTimeout(saveTimer.current);
  }, []);

  const show = (next: UiSize) => {
    showUiSize(next);
    onShown();
  };

  const change = (next: UiSize) => {
    wanted.current = next;
    setSize(next);
    if (next <= uiSize()) show(next);
    refitWindow(next / 100)
      .then((fitted) => {
        // Grow up to what the window has room for now; a later refit brings the rest
        const room = Math.min(wanted.current, Math.round(fitted * 100));
        if (room > uiSize()) show(room);
      })
      .catch(() => {});
    window.clearTimeout(saveTimer.current);
    saveTimer.current = window.setTimeout(() => saveUiSize(next).catch(() => {}), SAVE_DELAY_MS);
  };

  return [size, change] as const;
}
