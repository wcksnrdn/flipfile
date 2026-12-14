import { describe, expect, it } from "vitest";
import { DEFAULT_LOOK, frostAlphas, parseLook, shadeAlphas } from "./look";

describe("parseLook", () => {
  it("falls back to the default when nothing usable is stored", () => {
    expect(parseLook(null)).toEqual(DEFAULT_LOOK);
    expect(parseLook("")).toEqual(DEFAULT_LOOK);
    expect(parseLook("not json")).toEqual(DEFAULT_LOOK);
    expect(parseLook("null")).toEqual(DEFAULT_LOOK);
  });

  it("keeps each level within 0..100 and fills in what is missing", () => {
    expect(parseLook('{"frost":30,"shade":80}')).toEqual({ frost: 30, shade: 80 });
    expect(parseLook('{"frost":250,"shade":-5}')).toEqual({ frost: 100, shade: 0 });
    expect(parseLook('{"frost":20}')).toEqual({ frost: 20, shade: DEFAULT_LOOK.shade });
    expect(parseLook('{"frost":"lots"}')).toEqual(DEFAULT_LOOK);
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
});

describe("shadeAlphas", () => {
  it("never hides the glass entirely, and darkens with the shade", () => {
    expect(shadeAlphas(0).panel).toBeGreaterThan(0);
    expect(shadeAlphas(100).panel).toBeLessThan(1);
    expect(shadeAlphas(100).panel).toBeGreaterThan(shadeAlphas(0).panel);
  });
});
