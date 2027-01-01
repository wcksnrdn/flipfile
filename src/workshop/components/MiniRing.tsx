import { useMemo } from "react";
import { RING_OUTER, buildRing, segmentPath, type Item } from "../../rings/dropTarget";

const BOX = RING_OUTER + 4;
// Wider than the real ring's, so the slices stay apart at this size
const GAP = 9;

/** A small picture of a ring with this many slices */
export default function MiniRing({ slices, size = 52 }: { slices: number; size?: number }) {
  const paths = useMemo(() => {
    const ring = buildRing("custom", Array.from({ length: slices }, (_, i): Item => ({ id: String(i), label: "" })));
    return ring.items.map((_, i) => segmentPath(ring, i, undefined, undefined, GAP));
  }, [slices]);
  return (
    <svg className="ws-mini-ring" width={size} height={size} viewBox={`${-BOX} ${-BOX} ${BOX * 2} ${BOX * 2}`} aria-hidden="true">
      {paths.map((d, i) => (
        <path key={i} d={d} />
      ))}
      <circle r={36} />
    </svg>
  );
}
