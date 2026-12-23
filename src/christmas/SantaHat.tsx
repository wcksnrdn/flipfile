import { useEffect, useRef } from "react";
import { CORE_SIZE } from "../rings/dropTarget";
import { followJolts, Spring } from "./jolt";
import { seeded } from "./season";

// Drawn around (0, 0), the point of the circle it sits on; the brim follows the core's curve.

const R = CORE_SIZE / 2;
const BRIM_HALF = 0.86; // radians to each side of the top
const PUFFS = 15;

type Puff = { x: number; y: number; r: number };

/** The brim: a row of fluffy puffs along the circle's edge */
const BRIM: Puff[] = (() => {
  const random = seeded(12);
  return Array.from({ length: PUFFS }, (_, i) => {
    const a = -BRIM_HALF + (2 * BRIM_HALF * i) / (PUFFS - 1);
    const end = Math.abs(i / (PUFFS - 1) - 0.5) * 2;
    const at = R + 3 + (random() - 0.5) * 1.6;
    return { x: Math.sin(a) * at, y: R - Math.cos(a) * at, r: 8.3 - end ** 3 * 1.6 + random() * 0.9 };
  });
})();

/** The pompom's fluff, around its middle */
const POMPOM: Puff[] = Array.from({ length: 9 }, (_, i) => {
  const a = (i / 9) * Math.PI * 2;
  return { x: Math.cos(a) * 5.4, y: Math.sin(a) * 5.4, r: 4.4 + (i % 3) * 0.35 };
});

const BODY = "M -41 17 C -39 -8, -27 -37, -4 -49 C 8 -55, 24 -54, 33 -45 C 40 -37, 41 -12, 42 17 C 20 2, -20 2, -41 17 Z";
const TAIL = "M 1 -50.5 C 14 -57, 34 -54, 46 -39 C 54 -29, 58 -17, 60 -4 C 60.5 0, 54.5 1.5, 53 -2 C 48 -14, 40 -23, 29 -27 C 17 -31, 6 -38, 1 -50.5 Z";

/** Fluff: the shaded puffs underneath, then the lit ones a little higher */
function Fluff({ puffs }: { puffs: Puff[] }) {
  return (
    <>
      {puffs.map((p, i) => (
        <circle key={`s${i}`} cx={p.x + 0.4} cy={p.y + 1.4} r={p.r} fill="#a9bbd3" />
      ))}
      {puffs.map((p, i) => (
        <circle key={`m${i}`} cx={p.x} cy={p.y} r={p.r * 0.96} fill="#e6edf6" />
      ))}
      {puffs.map((p, i) => (
        <circle key={`l${i}`} cx={p.x - 0.7} cy={p.y - 1.6} r={p.r * 0.74} fill="url(#hat-fluff)" />
      ))}
    </>
  );
}

const Fluffy = () => (
  <radialGradient id="hat-fluff">
    <stop offset="0" stopColor="#ffffff" />
    <stop offset="0.6" stopColor="#ffffff" stopOpacity="0.95" />
    <stop offset="1" stopColor="#ffffff" stopOpacity="0" />
  </radialGradient>
);

function Body() {
  return (
    <>
      <defs>
        <linearGradient id="hat-body" gradientUnits="userSpaceOnUse" x1={-38} y1={-30} x2={42} y2={6}>
          <stop offset="0" stopColor="#f2505a" />
          <stop offset="0.35" stopColor="#d92635" />
          <stop offset="0.75" stopColor="#b01526" />
          <stop offset="1" stopColor="#7e0c1b" />
        </linearGradient>
      </defs>
      <path d={BODY} fill="url(#hat-body)" />
      {/* Folds in the velvet, and the light along its left side */}
      <path d="M -29 0 C -27 -18, -17 -34, -3 -42" className="hat-light" />
      <path d="M 3 -2 C 0 -14, 2 -24, 9 -33" className="hat-fold" />
      <path d="M 25 2 C 26 -8, 24 -17, 19 -25" className="hat-fold" />
      {/* The shade the folded-over tip throws on the hat */}
      <path d="M 1 -47 C 7 -34, 18 -26, 30 -22 C 36 -20, 40 -16, 41 -12 L 40 -34 Z" fill="#5e0713" opacity="0.38" />
    </>
  );
}

/** The folded-over tip and its pompom */
function Tail() {
  return (
    <>
      <defs>
        <linearGradient id="hat-tail" gradientUnits="userSpaceOnUse" x1={18} y1={-58} x2={40} y2={-12}>
          <stop offset="0" stopColor="#f7646b" />
          <stop offset="0.4" stopColor="#dd2b39" />
          <stop offset="1" stopColor="#a01122" />
        </linearGradient>
        <Fluffy />
      </defs>
      <path d={TAIL} fill="url(#hat-tail)" />
      <path d="M 11 -51 C 26 -53, 40 -43, 48 -27" className="hat-light" />
      <g transform="translate(57 0)">
        <circle r={7} fill="#e6edf6" />
        <Fluff puffs={POMPOM} />
        <circle cx={-1.4} cy={-1.8} r={6.5} fill="url(#hat-fluff)" />
      </g>
    </>
  );
}

function Brim() {
  return (
    <>
      <defs>
        <Fluffy />
      </defs>
      <Fluff puffs={BRIM} />
    </>
  );
}

/** The hat's drawing alone, still, to place inside an SVG */
export const HatDrawing = () => (
  <>
    <Body />
    <Tail />
    <Brim />
  </>
);

const VIEW = "-80 -80 160 160";

/**
 * The hat on the circle: tipped on the core, and hopping up onto the ring while it is open.
 * Its tip stirs now and then, and swings as the window is dragged. The three parts are
 * pictures of their own, so moving the tip never redraws the hat.
 */
export default function SantaHat() {
  const tailRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    // Degrees; clockwise it stops early, or the pompom would hide behind the brim
    const swing = new Spring(-42, 9);
    return followJolts(({ x, y }, dt) => {
      swing.step((y * 0.6 - x) * 11, dt);
      if (tailRef.current) tailRef.current.style.transform = swing.resting ? "" : `rotate(${swing.value.toFixed(2)}deg)`;
      return swing.resting;
    });
  }, []);

  return (
    <div className="santa-hat" aria-hidden="true">
      <svg viewBox={VIEW}>
        <Body />
      </svg>
      <div ref={tailRef} className="hat-tail">
        <div className="hat-sway">
          <svg viewBox={VIEW}>
            <Tail />
          </svg>
        </div>
      </div>
      <svg viewBox={VIEW}>
        <Brim />
      </svg>
    </div>
  );
}
