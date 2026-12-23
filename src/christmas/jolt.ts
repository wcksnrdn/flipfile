import { getCurrentWindow } from "@tauri-apps/api/window";

// Dragging the circle around shakes it like a snow globe: the snow is thrown the other way
// (Snowfall.tsx) and the hat's tip swings (SantaHat.tsx). This turns the window's moves
// into that push, which dies down by itself. Nothing runs while the window rests.

export type Push = { x: number; y: number };

const GAIN = 5;
const MAX_PUSH = 240;
const SETTLE_S = 0.55;
const MAX_STEP_S = 0.032;

const limit = (v: number) => Math.max(-MAX_PUSH, Math.min(MAX_PUSH, v));

/** What is left of a push `seconds` later */
export const settle = ({ x, y }: Push, seconds: number): Push => {
  const left = Math.exp(-Math.max(0, seconds) / SETTLE_S);
  return { x: x * left, y: y * left };
};

/** A push after the window moved by (dx, dy): against the move, and never past the limit */
export const pushed = (push: Push, dx: number, dy: number): Push => ({
  x: limit(push.x - dx * GAIN),
  y: limit(push.y - dy * GAIN),
});

/** A damped spring pulled by `force`, moved on by `dt` seconds; `value` stays within its limits */
export class Spring {
  value = 0;
  private speed = 0;
  constructor(
    private readonly min: number,
    private readonly max: number,
  ) {}

  step(force: number, dt: number) {
    this.speed += (force - this.value * 90 - this.speed * 5) * dt;
    this.value = Math.max(this.min, Math.min(this.max, this.value + this.speed * dt));
  }

  get resting() {
    return Math.abs(this.value) < 0.05 && Math.abs(this.speed) < 0.5;
  }
}

/**
 * Calls `step` each frame from a move of the window until it returns true (at rest), with
 * the push at that moment and the seconds since the last frame. Never with Reduce Motion.
 */
export function followJolts(step: (push: Push, dt: number) => boolean): () => void {
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
  let push: Push = { x: 0, y: 0 };
  let last = 0;
  let frame = 0;
  let from: Push | null = null;

  const tick = (now: number) => {
    const dt = Math.min(MAX_STEP_S, Math.max(0, now - last) / 1000);
    last = now;
    push = settle(push, dt);
    const settled = Math.abs(push.x) + Math.abs(push.y) < 0.5;
    frame = step(settled ? { x: 0, y: 0 } : push, dt) && settled ? 0 : requestAnimationFrame(tick);
  };
  const unlisten = getCurrentWindow().onMoved(({ payload: { x, y } }) => {
    if (from && !reduced.matches) {
      push = pushed(push, (x - from.x) / devicePixelRatio, (y - from.y) / devicePixelRatio);
      if (!frame) {
        last = performance.now();
        frame = requestAnimationFrame(tick);
      }
    }
    from = { x, y };
  });
  unlisten.catch(() => {});
  return () => {
    cancelAnimationFrame(frame);
    unlisten.then((stop) => stop()).catch(() => {});
  };
}
