import { describe, expect, it } from "vitest";
import { pushed, settle, Spring } from "./jolt";
import { makeFlakes, repeats } from "./snow";
import { snowCapPath } from "./snowCaps";

const deg = (d: number) => (d * Math.PI) / 180;

describe("snowCapPath", () => {
  it("lies on slices that face up and not on those that face down", () => {
    expect(snowCapPath(deg(-110), deg(-70), 118)).toMatch(/^M .* Z$/);
    expect(snowCapPath(deg(70), deg(110), 118)).toBe("");
  });

  it("stays on the edge, clear of the labels", () => {
    const points = [...snowCapPath(deg(-150), deg(-30), 118).matchAll(/(-?[\d.]+) (-?[\d.]+)/g)];
    const radii = points.map(([, x, y]) => Math.hypot(Number(x), Number(y)));
    expect(Math.min(...radii)).toBeGreaterThan(105);
    expect(Math.max(...radii)).toBeLessThan(123);
  });
});

describe("snow", () => {
  it("is the same for the same seed, and larger in the near layers", () => {
    const far = makeFlakes(20, 100, 80, 0.1, 1);
    expect(far).toEqual(makeFlakes(20, 100, 80, 0.1, 1));
    const near = makeFlakes(20, 100, 80, 0.9, 1);
    expect(Math.min(...near.map((f) => f.r))).toBeGreaterThan(Math.max(...far.map((f) => f.r)));
  });

  it("draws a flake on the tile's edge at both ends, so the snow joins", () => {
    expect(repeats(40, 3, 80)).toEqual([40]);
    expect(repeats(1, 3, 80)).toEqual([1, 81]);
    expect(repeats(79, 3, 80)).toEqual([79, -1]);
  });
});

describe("jolt", () => {
  it("pushes against the window's move, up to a limit, and dies down", () => {
    const push = pushed({ x: 0, y: 0 }, 10, -4);
    expect(push.x).toBeLessThan(0);
    expect(push.y).toBeGreaterThan(0);
    expect(pushed(push, 1e6, 0).x).toBe(pushed(push, 2e6, 0).x);
    expect(Math.abs(settle(push, 5).x)).toBeLessThan(1);
  });

  it("swings within its limits and comes to rest", () => {
    const spring = new Spring(-42, 9);
    for (let i = 0; i < 60; i++) {
      spring.step(9000, 0.016);
      expect(spring.value).toBeLessThanOrEqual(9);
    }
    for (let i = 0; i < 400; i++) spring.step(0, 0.016);
    expect(spring.resting).toBe(true);
  });
});
