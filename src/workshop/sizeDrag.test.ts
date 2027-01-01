import { describe, expect, it } from "vitest";
import { UI_SIZE_MAX, UI_SIZE_MIN } from "../shared/uiSize";
import { sizeAt, type SizeTrack } from "./sizeDrag";

const track: SizeTrack = { start: 400, travel: 240, drawn: 100, shift: 3.1 };
const thumbAt = (size: number, t: SizeTrack) =>
  t.start + t.shift * (size - t.drawn) + (t.travel / (UI_SIZE_MAX - UI_SIZE_MIN)) * (size - UI_SIZE_MIN);

describe("sizeAt", () => {
  it("puts the thumb of every size under the pointer", () => {
    for (let size = UI_SIZE_MIN; size <= UI_SIZE_MAX; size++) expect(sizeAt(thumbAt(size, track), track)).toBe(size);
  });

  it("answers the same however the circle was drawn when the track was measured", () => {
    const x = thumbAt(140, track);
    // The same track, measured after the circle grew to 170%
    const moved = { ...track, drawn: 170, start: track.start + track.shift * 70 };
    expect(sizeAt(x, moved)).toBe(sizeAt(x, track));
  });

  it("doesn't flip between two sizes in a hand held still", () => {
    const between = (thumbAt(140, track) + thumbAt(141, track)) / 2;
    expect(sizeAt(between + 0.5, track, 140)).toBe(140);
    expect(sizeAt(between - 0.5, track, 141)).toBe(141);
    expect(sizeAt(thumbAt(141, track), track, 140)).toBe(141);
    expect(sizeAt(thumbAt(200, track), track, 199)).toBe(200);
  });

  it("only grows as the pointer moves right, within the limits", () => {
    let last = UI_SIZE_MIN;
    for (let x = 0; x < 1500; x++) {
      const size = sizeAt(x, track);
      expect(size).toBeGreaterThanOrEqual(last);
      last = size;
    }
    expect(sizeAt(-500, track)).toBe(UI_SIZE_MIN);
    expect(last).toBe(UI_SIZE_MAX);
  });
});
