import { CORE_SIZE } from "../rings/dropTarget";
import Pine from "./Pine";
import Snowfall from "./Snowfall";

const R = CORE_SIZE / 2;
const STRIPES = 22;
const RIM_IN = R - 1.5;
const RIM_OUT = R + 3;
// How far around the rim each stripe slants, in stripes
const SLANT = 0.24;

const at = (radius: number, turn: number) => {
  const a = turn * Math.PI * 2;
  return `${(Math.cos(a) * radius).toFixed(2)} ${(Math.sin(a) * radius).toFixed(2)}`;
};

/** The red stripes of the candy cane around the core, slanted as if twisted */
const CANDY = Array.from({ length: STRIPES }, (_, i) => {
  const from = i / STRIPES;
  const to = (i + 0.5) / STRIPES;
  const slant = SLANT / STRIPES;
  return `M ${at(RIM_IN, from)} L ${at(RIM_OUT, from + slant)} A ${RIM_OUT} ${RIM_OUT} 0 0 1 ${at(RIM_OUT, to + slant)} L ${at(RIM_IN, to)} A ${RIM_IN} ${RIM_IN} 0 0 0 ${at(RIM_IN, from)} Z`;
}).join(" ");

/** Inside the core: a snow globe (hills, pines and falling snow) in a candy cane rim, all behind its text */
export default function SnowGlobe() {
  const mid = (RIM_IN + RIM_OUT) / 2;
  const width = RIM_OUT - RIM_IN;
  return (
    <span className="globe" aria-hidden="true">
      <span className="globe-inside">
        <svg viewBox={`${-R} ${-R} ${R * 2} ${R * 2}`}>
          <defs>
            <linearGradient id="globe-snow" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stopColor="#ffffff" />
              <stop offset="1" stopColor="#b9cde4" />
            </linearGradient>
          </defs>
          <path d="M -60 34 C -44 22, -26 24, -8 31 C 10 38, 30 20, 60 30 V 60 H -60 Z" fill="#9fc0dc" opacity="0.22" />
          <Pine x={-39} y={44} height={25} />
          <Pine x={-28} y={47} height={16} />
          <Pine x={40} y={43} height={28} />
          <Pine x={29} y={47} height={17} />
          <path d="M -60 42 C -40 34, -22 45, 0 45 C 20 45, 38 34, 60 41 V 60 H -60 Z" fill="url(#globe-snow)" />
        </svg>
        <Snowfall className="globe-snow" tile={150} count={30} seed={7} />
      </span>
      <svg className="globe-rim" viewBox={`${-R - 4} ${-R - 4} ${R * 2 + 8} ${R * 2 + 8}`}>
        <circle r={mid} fill="none" stroke="#fbf7f4" strokeWidth={width} />
        <path d={CANDY} fill="#d3202f" />
        {/* Round like a cane: lit along its middle, dark at both edges */}
        <circle r={RIM_IN + 0.5} fill="none" stroke="#3b0710" strokeOpacity="0.38" strokeWidth="1" />
        <circle r={RIM_OUT - 0.4} fill="none" stroke="#3b0710" strokeOpacity="0.28" strokeWidth="0.8" />
        <circle r={mid + 0.5} fill="none" stroke="#ffffff" strokeOpacity="0.5" strokeWidth="0.9" />
      </svg>
    </span>
  );
}
