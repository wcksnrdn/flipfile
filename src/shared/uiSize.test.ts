import { describe, expect, it, vi } from "vitest";
import { PhysicalPosition } from "@tauri-apps/api/dpi";
import { toCssPoint } from "../rings/dropTarget";
import { isUiSize, loadUiSize, saveUiSize, uiZoom } from "./uiSize";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

describe("interface size", () => {
  it("accepts the slider's sizes only", () => {
    expect([80, 95, 100, 135, 200].every(isUiSize)).toBe(true);
    expect([0, 75, 92, 137.5, 205, "150", null].some(isUiSize)).toBe(false);
  });

  it("takes the backend's size, and the default for anything unknown", async () => {
    invoke.mockResolvedValueOnce(150);
    expect(await loadUiSize()).toBe(150);
    expect(uiZoom()).toBe(1.5);

    invoke.mockResolvedValueOnce(92);
    expect(await saveUiSize(135)).toBe(100);
    expect(invoke).toHaveBeenLastCalledWith("ui_size_set", { size: 135 });
  });

  it("brings dropped files' positions into page pixels", async () => {
    invoke.mockResolvedValueOnce(150);
    await loadUiSize();
    // Scale factor 1, so the platforms' units agree and only the zoom remains
    expect(toCssPoint(new PhysicalPosition(300, 150), 1)).toEqual({ x: 200, y: 100 });

    invoke.mockResolvedValueOnce(100);
    await loadUiSize();
    expect(toCssPoint(new PhysicalPosition(300, 150), 1)).toEqual({ x: 300, y: 150 });
  });
});
