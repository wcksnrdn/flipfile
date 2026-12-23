import { useEffect, useRef, type CSSProperties } from "react";
import { RING_SCALE_EVENT, ringScale } from "../shared/uiSize";
import { followJolts, Spring } from "./jolt";
import { makeFlakes, repeats } from "./snow";

type Props = {
  className: string;
  /** Flakes in the box at once, about */
  count: number;
  /** On the stage, which is drawn at the ring's size: keeps the flakes sharp when it is large */
  onStage?: boolean;
  seed: number;
};

// Three layers, far to near, each drawn once and then only moved, by CSS animations that
// the compositor runs by itself. (Drawing the flakes every frame took a third of a core,
// for a circle that is always on screen.)
const LAYERS = [
  { depth: 0.1, share: 0.5, speed: 11 },
  { depth: 0.45, share: 0.32, speed: 17 },
  { depth: 0.9, share: 0.18, speed: 26 },
];
// How far a layer reaches past its box on every side (.snow-layer), so a shake never bares an edge
const REACH = 40;
const MAX_SHAKE = 30;
const MAX_SCALE = 2.5;
const SPRITE = 32;

/** One soft flake, stamped for all. Its faint blue edge shows it over a white window */
function flakeSprite() {
  const sprite = document.createElement("canvas");
  sprite.width = sprite.height = SPRITE;
  const ctx = sprite.getContext("2d");
  if (ctx) {
    const c = SPRITE / 2;
    const g = ctx.createRadialGradient(c, c, 0, c, c, c);
    g.addColorStop(0, "rgba(255, 255, 255, 1)");
    g.addColorStop(0.5, "rgba(255, 255, 255, 0.95)");
    g.addColorStop(0.68, "rgba(196, 216, 240, 0.5)");
    g.addColorStop(1, "rgba(120, 155, 205, 0)");
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, SPRITE, SPRITE);
  }
  return sprite;
}

/** Falling snow filling its box (sized by its class in christmas.css); dragging the window shakes it */
export default function Snowfall({ className, count, onStage = false, seed }: Props) {
  const boxRef = useRef<HTMLDivElement>(null);
  const shakeRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const box = boxRef.current;
    if (!box) return;
    const sprite = flakeSprite();
    const canvases = [...box.querySelectorAll("canvas")];

    // Each layer is its tile twice, one above the other: moved down by one tile, it starts over
    const draw = () => {
      const width = box.clientWidth + REACH * 2;
      const tile = box.clientHeight + REACH * 2;
      const scale = Math.min(MAX_SCALE, devicePixelRatio * (onStage ? ringScale() : 0.75));
      const crowd = (width * tile) / Math.max(1, box.clientWidth * box.clientHeight);
      canvases.forEach((canvas, i) => {
        const { depth, share, speed } = LAYERS[i];
        canvas.width = Math.round(width * scale);
        canvas.height = Math.round(tile * 2 * scale);
        canvas.style.animationDuration = `${(tile / speed).toFixed(1)}s`;
        const ctx = canvas.getContext("2d");
        if (!ctx) return;
        ctx.scale(scale, scale);
        for (const f of makeFlakes(Math.round(count * share * crowd), width, tile, depth, seed + i)) {
          const d = f.r * 3; // the sprite's solid part is about two thirds of it
          ctx.globalAlpha = f.alpha;
          for (const y of repeats(f.y, d / 2, tile)) {
            ctx.drawImage(sprite, f.x - d / 2, y - d / 2, d, d);
            ctx.drawImage(sprite, f.x - d / 2, y + tile - d / 2, d, d);
          }
        }
      });
    };
    // (also runs once now)
    const observer = new ResizeObserver(draw);
    observer.observe(box);
    if (onStage) window.addEventListener(RING_SCALE_EVENT, draw);

    const x = new Spring(-MAX_SHAKE, MAX_SHAKE);
    const y = new Spring(-MAX_SHAKE, MAX_SHAKE);
    const stop = followJolts((push, dt) => {
      x.step(push.x * 14, dt);
      y.step(push.y * 14, dt);
      const resting = x.resting && y.resting;
      if (shakeRef.current) {
        shakeRef.current.style.transform = resting ? "" : `translate(${x.value.toFixed(1)}px, ${y.value.toFixed(1)}px)`;
      }
      return resting;
    });
    return () => {
      observer.disconnect();
      window.removeEventListener(RING_SCALE_EVENT, draw);
      stop();
    };
  }, [count, onStage, seed]);

  return (
    <div ref={boxRef} className={`snow ${className}`} aria-hidden="true">
      <div ref={shakeRef} className="snow-shake">
        {LAYERS.map((l, i) => (
          <div key={l.depth} className="snow-layer" style={{ "--i": i } as CSSProperties}>
            <canvas />
          </div>
        ))}
      </div>
    </div>
  );
}
