import { UI_SIZE_MAX, UI_SIZE_MIN, type UiSize } from "../shared/uiSize";

// The Ring size slider sits in the panel beside the circle, and the panel moves right as the
// circle grows: the track runs from under the pointer while it is dragged. Reading the value
// off the track then feeds the move back into the value, which swings between the two ends.
// Here it comes from where the track will be once the circle has the new size, so the thumb
// ends up under the pointer and nothing is read back from the moving layout.

export type SizeTrack = {
  /** Where the thumb's centre is at the smallest size (page px), with the circle at `drawn` */
  start: number;
  /** How far the thumb travels from the smallest size to the largest (px) */
  travel: number;
  /** The size the circle was drawn at when this was measured */
  drawn: UiSize;
  /** How far the panel moves for each percent of size (px) */
  shift: number;
};

// How far past the last size (in percent) the pointer has to be for a new one: more than
// half, so a hand held still between two sizes doesn't flip between them
const HOLD = 0.7;

/** The size whose thumb is under `x` once the panel has moved for that size; `last` is the
 *  size the drag is at, kept until the pointer is clearly past it */
export function sizeAt(x: number, { start, travel, drawn, shift }: SizeTrack, last?: UiSize): UiSize {
  // x = start + shift * (size - drawn) + perPercent * (size - UI_SIZE_MIN), solved for size
  const perPercent = travel / (UI_SIZE_MAX - UI_SIZE_MIN);
  const size = (x - start + shift * drawn + perPercent * UI_SIZE_MIN) / (shift + perPercent);
  const kept = Math.max(UI_SIZE_MIN, Math.min(UI_SIZE_MAX, size));
  return last !== undefined && Math.abs(kept - last) < HOLD ? last : Math.round(kept);
}
