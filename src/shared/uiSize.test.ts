import { describe, expect, it, vi } from "vitest";
import { toRingPoint } from "../rings/dropTarget";
import { isUiSize, loadUiSize, ringScale, showUiSize } from "./uiSize";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

const setProperty = vi.fn();
const dispatchEvent = vi.fn();
vi.stubGlobal("document", { documentElement: { style: { setProperty } } });
vi.stubGlobal("window", { dispatchEvent });

describe("ring size", () => {
  it("accepts the slider's whole percents only", () => {
    expect([80, 95, 100, 137, 200].every(isUiSize)).toBe(true);
    expect([0, 79, 137.5, 201, "150", null].some(isUiSize)).toBe(false);
  });

  it("draws the circle at the backend's size, and at 100% for anything unknown", async () => {
    invoke.mockResolvedValueOnce(150);
    expect(await loadUiSize()).toBe(150);
    expect(ringScale()).toBe(1.5);
    expect(setProperty).toHaveBeenLastCalledWith("--ring-scale", "1.5");
    expect(dispatchEvent).toHaveBeenCalledWith(expect.objectContaining({ type: "ring-scale" }));

    expect(showUiSize(250)).toBe(100);
    expect(setProperty).toHaveBeenLastCalledWith("--ring-scale", "1");
  });

  it("maps pointer positions back onto the ring at 100%", () => {
    const center = { x: 160, y: 160 };
    showUiSize(200);
    expect(toRingPoint({ x: 360, y: 60 }, center)).toEqual({ x: 260, y: 110 });
    showUiSize(80);
    expect(toRingPoint({ x: 200, y: 160 }, center)).toEqual({ x: 210, y: 160 });
    showUiSize(100);
    expect(toRingPoint({ x: 37, y: 250 }, center)).toEqual({ x: 37, y: 250 });
  });
});
