import { describe, expect, it } from "vitest";
import { formatShortcut } from "./platform";

describe("formatShortcut", () => {
  it("writes Mac shortcuts with the Mac's symbols", () => {
    expect(formatShortcut(",", true)).toBe("⌘,");
    expect(formatShortcut("Z", true, { shift: true })).toBe("⇧⌘Z");
  });

  it("writes Ctrl shortcuts on Windows and Linux, never Cmd", () => {
    expect(formatShortcut(",", false)).toBe("Ctrl+,");
    expect(formatShortcut("Z", false, { shift: true })).toBe("Ctrl+Shift+Z");
    expect(formatShortcut("S", false)).not.toMatch(/Cmd|⌘/);
  });
});
