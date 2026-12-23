// Snow lying on the ring's slices: on the outer edge of each one that faces up, thickest at
// the top of the ring, tapered at the slice's corners, its underside in soft drips.

const STEP = 1.5; // px along the edge between two points
const RISE = 3.4; // px of snow above the edge
const DRIP = 9; // px it hangs down over the slice, at most (the labels start further in)

const smooth = (from: number, to: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - from) / (to - from)));
  return t * t * (3 - 2 * t);
};

/** The drips: a few sines that never line up, 0..1 along the edge */
const drips = (s: number) => 0.5 + 0.3 * Math.sin(s * 0.21) + 0.2 * Math.sin(s * 0.37 + 1.3);

const point = (radius: number, angle: number) => `${(Math.cos(angle) * radius).toFixed(2)} ${(Math.sin(angle) * radius).toFixed(2)}`;

/**
 * The snow on a slice whose outer edge runs from angle `from` to `to` (radians, clockwise,
 * -90° at the top) at `outer` px from the ring's centre; "" when that edge faces down.
 */
export function snowCapPath(from: number, to: number, outer: number): string {
  const steps = Math.max(8, Math.round(((to - from) * outer) / STEP));
  const top: string[] = [];
  const under: string[] = [];
  let snow = 0;
  for (let i = 0; i <= steps; i++) {
    const angle = from + ((to - from) * i) / steps;
    const along = (angle - from) * outer;
    const corner = smooth(0, 9, Math.min(along, (to - from) * outer - along));
    const depth = smooth(-0.05, 0.75, -Math.sin(angle)) * corner;
    snow = Math.max(snow, depth);
    top.push(point(outer + RISE * depth * (0.8 + 0.2 * Math.sin(along * 0.21)), angle));
    under.push(point(outer - depth * (2.5 + (DRIP - 2.5) * drips(angle * outer)), angle));
  }
  if (snow < 0.12) return "";
  return `M ${top.join(" L ")} L ${under.reverse().join(" L ")} Z`;
}
