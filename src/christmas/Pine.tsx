type Props = {
  /** Where its trunk meets the ground */
  x: number;
  y: number;
  height: number;
  /** One flat colour and no trunk, for a forest far away behind its snow */
  flat?: string;
};

// Drawn 40 tall on (0, 0): three tiers, each with snow on its shoulders
const TIERS = [
  { top: -28, base: -5, half: 13 },
  { top: -34, base: -15, half: 10.5 },
  { top: -40, base: -25, half: 7.5 },
];

const tier = ({ top, base, half }: (typeof TIERS)[number]) =>
  `M 0 ${top} L ${half} ${base} Q ${half / 2} ${base + 3} 0 ${base + 0.5} Q ${-half / 2} ${base + 3} ${-half} ${base} Z`;

const snowOn = ({ top, base, half }: (typeof TIERS)[number]) => {
  const y = top + (base - top) * 0.52;
  const w = half * 0.52;
  return `M 0 ${top - 0.6} L ${w} ${y} Q ${w * 0.55} ${y - 2} ${w * 0.3} ${y + 1.6} Q 0 ${y - 1.5} ${-w * 0.35} ${y + 2} Q ${-w * 0.6} ${y - 1.5} ${-w} ${y} Z`;
};

/** A snowy pine tree */
export default function Pine({ x, y, height, flat }: Props) {
  return (
    <g transform={`translate(${x} ${y}) scale(${height / 40})`}>
      {!flat && <rect x={-1.6} y={-6} width={3.2} height={8} fill="#4a2f22" />}
      {TIERS.map((t, i) => (
        <g key={t.top}>
          <path d={tier(t)} fill={flat ?? ["#0f4a34", "#14593e", "#1b6b4b"][i]} />
          {!flat && <path d={snowOn(t)} fill="#f1f6fc" />}
        </g>
      ))}
    </g>
  );
}
