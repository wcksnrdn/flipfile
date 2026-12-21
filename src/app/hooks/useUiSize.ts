import { useEffect, useState } from "react";
import { loadUiSize, saveUiSize, showUiSize, uiSize, type UiSize } from "../../shared/uiSize";
import { refitWindow } from "../../workshop/workshopWindow";

/** The circle's size (Ring Workshop), shown as it changes and kept by the backend.
 *  `onRefit` runs once the window fits the circle (the glass disc recentres). */
export function useUiSize(onRefit: () => void) {
  const [size, setSize] = useState<UiSize>(uiSize);

  useEffect(() => {
    loadUiSize()
      .then(setSize)
      .catch(() => {});
  }, []);

  const change = (next: UiSize) => {
    setSize(showUiSize(next));
    refitWindow()
      .then(onRefit)
      .catch(() => {});
    saveUiSize(next).catch(() => {});
  };

  return [size, change] as const;
}
