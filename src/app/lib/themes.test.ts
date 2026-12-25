import { describe, expect, it } from "vitest";
import { CHRISTMAS_THEME, CUSTOM_THEME, THEMES, hslToRgb, themeHues, themeTokens, type Hues } from "./themes";

// WCAG contrast of white text over an "r, g, b" colour
const contrastWithWhite = (triplet: string) => {
  const lin = (v: number) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
  const [r, g, b] = triplet.split(",").map((v) => lin(Number(v) / 255));
  return 1.05 / (0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05);
};

describe("hslToRgb", () => {
  it("converts the primaries and greys", () => {
    expect(hslToRgb(0, 1, 0.5)).toEqual([255, 0, 0]);
    expect(hslToRgb(120, 1, 0.5)).toEqual([0, 255, 0]);
    expect(hslToRgb(240, 1, 0.5)).toEqual([0, 0, 255]);
    expect(hslToRgb(77, 0, 0.5)).toEqual([128, 128, 128]);
  });
});

describe("themeTokens", () => {
  it("keeps every theme's shade dark under white text, at any hue", () => {
    const tint = (hues: Hues) => themeTokens(hues)["--theme-tint-rgb"];
    for (const t of THEMES) expect(contrastWithWhite(themeTokens(t.hues, t.tone)["--theme-tint-rgb"])).toBeGreaterThan(7);
    for (let h = 0; h < 360; h += 15) expect(contrastWithWhite(tint({ tint: h, accent: h }))).toBeGreaterThan(7);
  });

  it("tells themes that share a hue apart by their tone", () => {
    const rose = THEMES.find((t) => t.id === "rose")!;
    const burgundy = THEMES.find((t) => t.id === "burgundy")!;
    expect(themeTokens(burgundy.hues, burgundy.tone)["--accent"]).not.toBe(themeTokens(rose.hues, rose.tone)["--accent"]);
  });

  it("writes white on an accent too deep for dark text", () => {
    const { hues, tone } = THEMES.find((t) => t.id === CHRISTMAS_THEME)!;
    const tokens = themeTokens(hues, tone);
    const accent = [1, 3, 5].map((i) => parseInt(tokens["--accent"].slice(i, i + 2), 16)).join(", ");
    expect(tokens["--accent-text"]).toBe("#ffffff");
    expect(contrastWithWhite(accent)).toBeGreaterThan(4.5);
  });

  it("is the neutral look for Midnight", () => {
    expect(themeTokens({ tint: null, accent: null })["--accent"]).toBe("#ffffff");
  });
});

describe("THEMES", () => {
  it("has a unique id for each theme, none of them the custom one", () => {
    const ids = THEMES.map((t) => t.id);
    expect(new Set(ids).size).toBe(ids.length);
    expect(ids).not.toContain(CUSTOM_THEME);
  });
});

describe("themeHues", () => {
  it("uses the user's hues for the custom theme, and Midnight for an unknown one", () => {
    expect(themeHues(CUSTOM_THEME, { tint: 10, accent: 20 })).toEqual({ tint: 10, accent: 20 });
    expect(themeHues("gone", { tint: 10, accent: 20 })).toEqual(THEMES[0].hues);
  });
});
