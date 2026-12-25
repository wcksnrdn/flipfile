import { seeded } from "./season";

// The flakes of one layer of falling snow (Snowfall.tsx), scattered over a tile that
// repeats in both directions.

export type Flake = { x: number; y: number; r: number; alpha: number };

/** `depth`: 0 for the farthest layer (small, faint) to 1 for the nearest */
export function makeFlakes(count: number, width: number, height: number, depth: number, seed: number): Flake[] {
  const random = seeded(seed);
  return Array.from({ length: count }, () => {
    const near = Math.min(1, Math.max(0, depth + (random() - 0.5) * 0.35));
    return { x: random() * width, y: random() * height, r: 0.7 + near * 1.6, alpha: 0.45 + near * 0.55 };
  });
}

/** Where to draw a flake so the tile joins itself: again past the edge it hangs over */
export function repeats(at: number, r: number, size: number): number[] {
  if (at < r) return [at, at + size];
  if (at > size - r) return [at, at - size];
  return [at];
}
