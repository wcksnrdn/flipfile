import { useRef, type CSSProperties } from "react";
import { useElementSize } from "../shared/useElementSize";
import Pine from "./Pine";
import Snowfall from "./Snowfall";
import { seeded, useChristmas } from "./season";

const COLOURS = [
  { bulb: "#ff4d55", glow: "rgba(255, 90, 96, 0.75)" },
  { bulb: "#ffc940", glow: "rgba(255, 207, 92, 0.75)" },
  { bulb: "#3ddc84", glow: "rgba(79, 229, 148, 0.75)" },
  { bulb: "#5cb8ff", glow: "rgba(112, 194, 255, 0.75)" },
];
const SWAG = 150; // px between two hooks, about
const PER_SWAG = 5;
const HOOK_Y = 3;
const SAG = 13;

/** A string of lights hung along the top edge, its bulbs twinkling one after another */
function StringLights({ width }: { width: number }) {
  if (!width) return null;
  const swags = Math.max(2, Math.round(width / SWAG));
  const swag = width / swags;
  const wire = Array.from({ length: swags }, (_, i) => `Q ${(i + 0.5) * swag} ${HOOK_Y + SAG * 2} ${(i + 1) * swag} ${HOOK_Y}`);
  const bulbs = Array.from({ length: swags * PER_SWAG }, (_, i) => {
    const t = ((i % PER_SWAG) + 0.5) / PER_SWAG;
    return {
      x: (Math.floor(i / PER_SWAG) + t) * swag,
      y: HOOK_Y + SAG * 4 * t * (1 - t),
      lean: (0.5 - t) * -26,
      ...COLOURS[i % COLOURS.length],
    };
  });
  return (
    <>
      {/* The glows are elements of their own: twinkling then never redraws the string */}
      {bulbs.map((b, i) => (
        <span key={i} className="light-glow" style={{ left: b.x, top: b.y + 7, "--i": i, "--glow": b.glow } as CSSProperties} />
      ))}
      <svg className="lights" width={width} height={44} viewBox={`0 0 ${width} 44`}>
      <path d={`M 0 ${HOOK_Y} ${wire.join(" ")}`} fill="none" stroke="#06140e" strokeOpacity="0.55" strokeWidth="2.4" />
      <path d={`M 0 ${HOOK_Y} ${wire.join(" ")}`} fill="none" stroke="#2f7a55" strokeWidth="1.3" />
      {bulbs.map((b, i) => (
        <g key={i} transform={`translate(${b.x} ${b.y}) rotate(${b.lean})`}>
          <rect x={-1.9} y={-1} width={3.8} height={4} rx={1} fill="#1d5a3e" />
          <path d="M 0 2.6 C 4.4 3.6, 3.6 9.4, 0 12.4 C -3.6 9.4, -4.4 3.6, 0 2.6 Z" fill={b.bulb} />
          <ellipse cx={-1.1} cy={5.8} rx={0.8} ry={1.7} fill="#ffffff" opacity="0.75" />
        </g>
      ))}
      </svg>
    </>
  );
}

const FOREST = (() => {
  const random = seeded(31);
  return Array.from({ length: 34 }, (_, i) => ({ x: i * 36 + random() * 22, height: 38 + random() * 44 }));
})();
const FOREST_WIDTH = 1200;

/** A snowy forest along the bottom, dim enough to read over */
function Forest() {
  return (
    <svg className="forest" viewBox={`0 0 ${FOREST_WIDTH} 130`} preserveAspectRatio="xMinYMax slice">
      <path d="M 0 74 C 150 40, 300 58, 460 70 C 640 42, 820 48, 980 68 C 1080 50, 1150 52, 1200 60 V 130 H 0 Z" fill="#a9cbe0" opacity="0.13" />
      <g opacity="0.5">
        {FOREST.map((t) => (
          <Pine key={t.x} x={t.x} y={112} height={t.height} flat="#0c3a2a" />
        ))}
      </g>
      <path d="M 0 106 C 120 92, 260 112, 420 104 C 600 94, 760 114, 900 104 C 1040 94, 1130 108, 1200 100 V 130 H 0 Z" fill="#dce9f5" opacity="0.42" />
    </svg>
  );
}

/** Behind the Workshop's cards: a forest and falling snow; along its top, a string of lights */
export function WorkshopDecor() {
  const ref = useRef<HTMLDivElement>(null);
  const { width } = useElementSize(ref);
  return (
    <>
      <div ref={ref} className="ws-scene" aria-hidden="true">
        <Forest />
        <Snowfall className="ws-snow" tile={480} count={44} seed={3} />
      </div>
      <div className="ws-lights" aria-hidden="true">
        <StringLights width={width} />
      </div>
    </>
  );
}

// The icing along a card's top edge, longer than any card: the card cuts it to its width
const ICING_WIDTH = 2400;
const ICING = (() => {
  const depth = (x: number) => 5.4 + Math.sin(x * 0.068 + 0.4) * 1.6 + Math.sin(x * 0.151 + 2.1) * 1.5 + Math.sin(x * 0.027) * 1.2;
  const points = Array.from({ length: ICING_WIDTH / 2 + 1 }, (_, i) => `L ${i * 2} ${depth(i * 2).toFixed(1)}`);
  return `M 0 0 ${points.join(" ")} L ${ICING_WIDTH} 0 Z`;
})();

/** Snow lying along the top edge of a card; nothing outside the Christmas theme. `from` picks
 *  the stretch of icing (px), so no two cards wear the same */
export function SnowTop({ from }: { from: number }) {
  if (!useChristmas()) return null;
  return (
    <svg className="snow-top" aria-hidden="true">
      <path d={ICING} transform={`translate(${-from} 1.4)`} fill="#6f8fb0" opacity="0.55" />
      <path d={ICING} transform={`translate(${-from} 0)`} fill="#f7fbff" />
    </svg>
  );
}
