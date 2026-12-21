import { invoke } from "@tauri-apps/api/core";
import { CORE_SIZE, HOVER_POP, RING_OUTER, type Point } from "../../rings/dropTarget";
import { ringScale } from "../../shared/uiSize";

// Native glass disc (macOS): core-sized while idle, covers the whole ring while dragging.
// Diameters are for the ring at 100%; sendGlass draws them at the ring's size.
export const GLASS_IDLE = CORE_SIZE;
export const GLASS_OPEN = (RING_OUTER + HOVER_POP) * 2;

// Approximates the CSS spring cubic-bezier(0.34, 1.56, 0.64, 1) used by the segments.
export const easeOutBack = (t: number) => 1 + 2.2 * (t - 1) ** 3 + 1.2 * (t - 1) ** 2;
export const easeInOut = (t: number) => (t < 0.5 ? 4 * t ** 3 : 1 - (-2 * t + 2) ** 3 / 2);

/** Fired on window when the circle's glass changes style (useNativeGlass resends the disc) */
export const GLASS_STYLE_EVENT = "glass-style";

// Whether the circle blurs what is behind it (Ring Look, look.ts) or is clear glass
let blurBehind = true;

export function setBlurBehind(on: boolean) {
  if (on === blurBehind) return;
  blurBehind = on;
  window.dispatchEvent(new Event(GLASS_STYLE_EVENT));
}

/** Places the glass disc around `center`; resolves false where native glass is unavailable */
export const sendGlass = (center: Point, diameter: number) =>
  invoke<boolean>("set_glass", { cx: center.x, cy: center.y, diameter: diameter * ringScale(), blurred: blurBehind });

/** Places the glass card behind a panel beside the circle (`rect` in page points), or hides it with an empty one */
export const sendPanelGlass = (rect: { x: number; y: number; width: number; height: number }, radius: number, alpha: number) =>
  invoke<boolean>("set_glass", {
    cx: rect.x + rect.width / 2,
    cy: rect.y + rect.height / 2,
    diameter: 0,
    width: rect.width,
    height: rect.height,
    radius,
    panel: true,
    alpha,
  });
