import { useEffect, useRef, useState } from "react";
import type { Point } from "../../rings/dropTarget";
import { RING_SCALE_EVENT } from "../../shared/uiSize";
import { easeInCubic, easeOutBack, GLASS_FOLLOW_EVENT, GLASS_IDLE, GLASS_OPEN, sendGlass } from "../lib/glass";

const GROW_MS = 420;
// As long as the segments take to fall into the core (ring.css), so the disc never leaves them outside
const SHRINK_MS = 480;

type Options = {
  coreCenter: () => Point;
  /** The ring is showing: the disc grows to cover it */
  open: boolean;
  /** A panel is open beside the circle (the Workshop, the Photo Editor): the window can be resized, so the disc follows its center */
  panelOpen: boolean;
};

/** The native glass disc behind the ring (macOS only); returns whether it is in use */
export function useNativeGlass({ coreCenter, open, panelOpen }: Options) {
  const [nativeGlass, setNativeGlass] = useState(false);
  const size = useRef(GLASS_IDLE);

  // Native glass is only available on macOS; elsewhere the command returns false
  useEffect(() => {
    sendGlass(coreCenter(), GLASS_IDLE)
      .then(setNativeGlass)
      .catch(() => setNativeGlass(false));
  }, [coreCenter]);

  // Grow / shrink the glass disc in step with the ring animation
  useEffect(() => {
    if (!nativeGlass) return;
    const from = size.current;
    const to = open ? GLASS_OPEN : GLASS_IDLE;
    if (from === to) return;
    const duration = open ? GROW_MS : SHRINK_MS;
    const ease = open ? easeOutBack : easeInCubic;
    const start = performance.now();
    let frame = 0;

    const step = (now: number) => {
      const t = Math.min(1, (now - start) / duration);
      size.current = from + (to - from) * ease(t);
      sendGlass(coreCenter(), size.current);
      if (t < 1) frame = requestAnimationFrame(step);
    };
    frame = requestAnimationFrame(step);
    return () => cancelAnimationFrame(frame);
  }, [open, nativeGlass, coreCenter]);

  // A new ring size moves the circle and changes its size, a new glass style (blurred or
  // clear) changes the disc, and a resized window may move the core: the disc follows at
  // the size it has right now, so a grow or shrink in progress carries on. Not tied to
  // nativeGlass, which may still be unknown then.
  useEffect(() => {
    const follow = () => sendGlass(coreCenter(), size.current).catch(() => {});
    window.addEventListener(RING_SCALE_EVENT, follow);
    window.addEventListener(GLASS_FOLLOW_EVENT, follow);
    return () => {
      window.removeEventListener(RING_SCALE_EVENT, follow);
      window.removeEventListener(GLASS_FOLLOW_EVENT, follow);
    };
  }, [coreCenter]);

  // Keep the disc aligned with the ring center whenever the panel's window is resized
  useEffect(() => {
    if (!panelOpen) return;
    const onResize = () => sendGlass(coreCenter(), size.current).catch(() => {});
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, [panelOpen, coreCenter]);

  return nativeGlass;
}
