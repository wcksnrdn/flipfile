import { useEffect, useId, useMemo, useRef, type CSSProperties } from "react";
import { followJolts, Spring } from "./jolt";
import { makeFlakes, repeats } from "./snow";

type Props = {
  className: string;
  /** The square of snow that repeats over the box, px */
  tile: number;
  /** Flakes in each tile */
  count: number;
  seed: number;
};

// Three layers, far to near, each drawn once and then only moved, by CSS animations that
// the compositor runs by itself: drawing the flakes every frame took a third of a core, for
// a circle that is always on screen. SVG and not canvas: WebKit stalls for most of a second
// when it lets go of large canvases, right as the Workshop closes.
const LAYERS = [
  { depth: 0.1, share: 0.5, speed: 11 },
  { depth: 0.45, share: 0.32, speed: 17 },
  { depth: 0.9, share: 0.18, speed: 26 },
];
// Less than a layer reaches past its box (.snow-layer), so a shake never bares an edge
const MAX_SHAKE = 30;

/** Falling snow filling its box (sized by its class in christmas.css); dragging the window shakes it */
export default function Snowfall({ className, tile, count, seed }: Props) {
  const id = useId();
  const shakeRef = useRef<HTMLDivElement>(null);
  const layers = useMemo(
    () => LAYERS.map(({ depth, share }, i) => makeFlakes(Math.max(1, Math.round(count * share)), tile, tile, depth, seed + i)),
    [count, tile, seed]
  );

  useEffect(() => {
    const x = new Spring(-MAX_SHAKE, MAX_SHAKE);
    const y = new Spring(-MAX_SHAKE, MAX_SHAKE);
    return followJolts((push, dt) => {
      x.step(push.x * 14, dt);
      y.step(push.y * 14, dt);
      const resting = x.resting && y.resting;
      if (shakeRef.current) {
        shakeRef.current.style.transform = resting ? "" : `translate(${x.value.toFixed(1)}px, ${y.value.toFixed(1)}px)`;
      }
      return resting;
    });
  }, []);

  return (
    <div className={`snow ${className}`} style={{ "--tile": `${tile}px` } as CSSProperties} aria-hidden="true">
      <div ref={shakeRef} className="snow-shake">
        {layers.map((flakes, i) => (
          <div key={i} className="snow-layer" style={{ "--i": i } as CSSProperties}>
            <svg style={{ animationDuration: `${(tile / LAYERS[i].speed).toFixed(1)}s` }}>
              <defs>
                {/* Soft, with a faint blue edge that shows it over a white window */}
                <radialGradient id={`${id}flake${i}`}>
                  <stop offset="0.5" stopColor="#ffffff" />
                  <stop offset="0.68" stopColor="#c4d8f0" stopOpacity="0.5" />
                  <stop offset="1" stopColor="#789bcd" stopOpacity="0" />
                </radialGradient>
                <pattern id={`${id}tile${i}`} width={tile} height={tile} patternUnits="userSpaceOnUse">
                  {flakes.flatMap(({ x, y, r, alpha }, n) =>
                    repeats(x, r * 1.5, tile).flatMap((cx) =>
                      repeats(y, r * 1.5, tile).map((cy) => (
                        <circle key={`${n} ${cx} ${cy}`} cx={cx} cy={cy} r={r * 1.5} fill={`url(#${id}flake${i})`} opacity={alpha} />
                      ))
                    )
                  )}
                </pattern>
              </defs>
              <rect width="100%" height="100%" fill={`url(#${id}tile${i})`} />
            </svg>
          </div>
        ))}
      </div>
    </div>
  );
}
