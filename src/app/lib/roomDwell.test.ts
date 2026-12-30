import { describe, expect, it } from "vitest";
import { DEFAULT_ROOM_DWELL, ROOM_DWELL_MAX, ROOM_DWELL_MIN, formatRoomDwell, parseRoomDwell } from "./roomDwell";

describe("room dwell", () => {
  it("keeps a stored wait within the slider's range", () => {
    expect(parseRoomDwell("300")).toBe(300);
    expect(parseRoomDwell(String(ROOM_DWELL_MIN))).toBe(ROOM_DWELL_MIN);
    expect(parseRoomDwell(String(ROOM_DWELL_MAX))).toBe(ROOM_DWELL_MAX);
  });

  it("falls back to the default for anything else", () => {
    for (const raw of [null, "", "fast", "0", "-500", "99999", "300.5", "NaN"]) {
      expect(parseRoomDwell(raw)).toBe(DEFAULT_ROOM_DWELL);
    }
  });

  it("shows seconds", () => {
    expect([200, 250, 500, 1000, 1500].map(formatRoomDwell)).toEqual(["0.2 s", "0.25 s", "0.5 s", "1 s", "1.5 s"]);
  });
});
