import { useEffect, useState } from "react";
import { loadUiSize, saveUiSize, uiSize, type UiSize } from "../../shared/uiSize";
import { refitWindow } from "../../workshop/workshopWindow";

/** The interface size (Ring Workshop): kept by the backend, the window refitted as it changes.
 *  `onRefit` runs once the window has its new size (the glass disc recentres). */
export function useUiSize(onRefit: () => void) {
  const [size, setSize] = useState<UiSize>(uiSize);

  useEffect(() => {
    loadUiSize()
      .then(setSize)
      .catch(() => {});
  }, []);

  const change = (next: UiSize) => {
    setSize(next);
    saveUiSize(next)
      .then(setSize)
      .then(refitWindow)
      .then(onRefit)
      .catch(() => {});
  };

  return [size, change] as const;
}
