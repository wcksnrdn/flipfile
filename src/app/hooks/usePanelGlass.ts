import { useEffect, type RefObject } from "react";
import { RING_SCALE_EVENT } from "../../shared/uiSize";
import { sendPanelGlass } from "../lib/glass";

// The card's corner radius (.workshop in workshop/styles/panel.css)
const RADIUS = 22;
// Frames in a row without a change before following stops
const SETTLED_FRAMES = 8;

/**
 * Native glass behind a panel beside the circle (macOS). The panel slides and fades in and
 * out with CSS (workshop/styles/motion.css), so while anything moves the glass follows the
 * card's drawn box and opacity frame by frame, then rests until the next animation or resize.
 */
export function usePanelGlass(ref: RefObject<HTMLElement | null>, enabled: boolean) {
  useEffect(() => {
    const el = ref.current;
    if (!enabled || !el) return;
    let frame = 0;
    let still = 0;
    let last = "";

    const step = () => {
      const r = el.getBoundingClientRect();
      const alpha = Number(getComputedStyle(el).opacity);
      const key = `${r.x},${r.y},${r.width},${r.height},${alpha}`;
      if (key !== last) {
        last = key;
        still = 0;
        sendPanelGlass(r, RADIUS, alpha).catch(() => {});
      } else still++;
      frame = still < SETTLED_FRAMES ? requestAnimationFrame(step) : 0;
    };
    const follow = () => {
      still = 0;
      if (!frame) frame = requestAnimationFrame(step);
    };

    follow();
    el.addEventListener("animationstart", follow);
    window.addEventListener("resize", follow);
    // A new circle size moves the panel without resizing it
    window.addEventListener(RING_SCALE_EVENT, follow);
    const observer = new ResizeObserver(follow);
    observer.observe(el);
    return () => {
      cancelAnimationFrame(frame);
      el.removeEventListener("animationstart", follow);
      window.removeEventListener("resize", follow);
      window.removeEventListener(RING_SCALE_EVENT, follow);
      observer.disconnect();
      sendPanelGlass({ x: 0, y: 0, width: 0, height: 0 }, RADIUS, 0).catch(() => {});
    };
  }, [ref, enabled]);
}
