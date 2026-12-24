import { cls } from "../shared/cls";
import Pine from "./Pine";
import { HatDrawing } from "./SantaHat";

/** The Christmas theme in Ring Look's picker: a small winter scene above the plain colours */
export default function ChristmasCard({ active, onPick }: { active: boolean; onPick: () => void }) {
  return (
    <button type="button" className={cls("xmas-card", active && "active")} onClick={onPick} aria-pressed={active}>
      <svg className="xmas-card-scene" viewBox="-440 0 700 64" preserveAspectRatio="xMaxYMax slice" aria-hidden="true">
        <circle cx={226} cy={15} r={7} fill="#fdf3d0" opacity="0.9" />
        <path d="M -440 50 C -330 30, -230 52, -120 44 C -70 40, -40 54, 0 48 C 60 26, 120 44, 170 38 C 210 30, 240 34, 260 40 V 64 H -440 Z" fill="#9fc3dc" opacity="0.28" />
        {[
          [20, 24],
          [44, 34],
          [66, 22],
          [196, 27],
          [218, 38],
          [243, 28],
        ].map(([x, height]) => (
          <Pine key={x} x={x} y={57} height={height} />
        ))}
        <path d="M -440 58 C -320 52, -220 61, -110 57 C -60 55, -40 60, 0 55 C 50 48, 100 58, 150 54 C 190 50, 230 58, 260 53 V 64 H -440 Z" fill="#eef5fc" />
        {[
          [-250, 10],
          [-196, 26],
          [-140, 13],
          [-92, 30],
          [-48, 9],
          [-20, 27],
          [14, 12],
          [58, 20],
          [92, 9],
          [104, 32],
          [178, 14],
          [188, 30],
          [205, 8],
          [250, 24],
        ].map(([x, y]) => (
          <circle key={x} cx={x} cy={y} r={1.2} fill="#ffffff" opacity="0.85" />
        ))}
        {/* The circle in its hat */}
        <g transform="translate(140 41)">
          <circle r={17} fill="#0b2b20" stroke="#ffffff" strokeOpacity="0.55" />
          <circle r={5} fill="#db2436" />
          <g transform="rotate(12) translate(0 -17) scale(0.28)">
            <HatDrawing />
          </g>
        </g>
      </svg>
      <span className="xmas-card-text">
        <span className="xmas-card-name">Christmas</span>
        <span className="xmas-card-desc">A Santa hat, falling snow and lights</span>
      </span>
    </button>
  );
}
