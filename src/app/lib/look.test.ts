import { describe, expect, it } from "vitest";
import { christmasGreeting, DEFAULT_LOOK, frostAlphas, parseLook, shadeAlphas } from "./look";

describe("parseLook", () => {
  it("falls back to the default when nothing usable is stored", () => {
    expect(parseLook(null)).toEqual(DEFAULT_LOOK);
    expect(parseLook("")).toEqual(DEFAULT_LOOK);
    expect(parseLook("not json")).toEqual(DEFAULT_LOOK);
    expect(parseLook("null")).toEqual(DEFAULT_LOOK);
  });

  it("keeps each level within 0..100 and fills in what is missing", () => {
    expect(parseLook('{"frost":30,"shade":80}')).toMatchObject({ frost: 30, shade: 80 });
    expect(parseLook('{"frost":250,"shade":-5}')).toMatchObject({ frost: 100, shade: 0 });
    expect(parseLook('{"frost":20}')).toEqual({ ...DEFAULT_LOOK, frost: 20 });
    expect(parseLook('{"frost":"lots"}')).toEqual(DEFAULT_LOOK);
  });

  it("keeps known themes only, and custom hues on the colour wheel", () => {
    expect(parseLook('{"theme":"ocean"}').theme).toBe("ocean");
    expect(parseLook('{"theme":"custom"}').theme).toBe("custom");
    expect(parseLook('{"theme":"neon-party"}').theme).toBe(DEFAULT_LOOK.theme);
    expect(parseLook('{"custom":{"tint":400,"accent":-30}}').custom).toEqual({ tint: 40, accent: 330 });
    expect(parseLook('{"custom":{"tint":"red"}}').custom).toEqual(DEFAULT_LOOK.custom);
  });

  it("blurs behind the circle unless that was turned off", () => {
    expect(DEFAULT_LOOK.blur).toBe(true);
    expect(parseLook('{"frost":20}').blur).toBe(true); // saved before the option existed
    expect(parseLook('{"blur":false}').blur).toBe(false);
    expect(parseLook('{"blur":"no"}').blur).toBe(true);
  });
});

describe("christmasGreeting", () => {
  const christmas = new Date(2026, 11, 24);
  const ocean = { ...DEFAULT_LOOK, theme: "ocean", frost: 20 };

  it("puts the Christmas theme on once, keeping the rest of the look", () => {
    expect(christmasGreeting(ocean, false, christmas)).toEqual({ ...ocean, theme: "christmas" });
    expect(christmasGreeting(ocean, true, christmas)).toBe(ocean);
  });

  it("leaves the look alone once the season is over", () => {
    expect(christmasGreeting(ocean, false, new Date(2027, 0, 7))).toBe(ocean);
    expect(christmasGreeting(ocean, false, new Date(2027, 5, 1))).toBe(ocean);
  });
});

describe("frostAlphas", () => {
  it("is clear at 0", () => {
    expect(frostAlphas(0)).toMatchObject({ slice: 0, nav: 0, category: 0 });
  });

  it("keeps Back / More lighter and the lobby's categories stronger", () => {
    const { slice, nav, category } = frostAlphas(DEFAULT_LOOK.frost);
    expect(nav).toBeLessThan(slice);
    expect(category).toBeGreaterThan(slice);
    expect(frostAlphas(100).category).toBeLessThanOrEqual(1);
  });

  it("darkens the labels' band and halo as the frost thickens", () => {
    expect(frostAlphas(100).halo).toBeGreaterThan(frostAlphas(0).halo);
    expect(frostAlphas(100).band).toBeGreaterThan(frostAlphas(0).band);
  });

  it("keeps a shade under the core's text, even with no frost", () => {
    expect(frostAlphas(0).core).toBeGreaterThan(0);
    expect(frostAlphas(100).core).toBeGreaterThan(frostAlphas(0).core);
    expect(frostAlphas(100).core).toBeLessThanOrEqual(1);
  });
});

describe("shadeAlphas", () => {
  it("never hides the glass entirely, and darkens with the shade", () => {
    expect(shadeAlphas(0).panel).toBeGreaterThan(0);
    expect(shadeAlphas(100).panel).toBeLessThan(1);
    expect(shadeAlphas(100).panel).toBeGreaterThan(shadeAlphas(0).panel);
  });
});
