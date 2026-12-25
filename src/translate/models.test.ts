import { languageLabel, systemLanguage } from "./models";
import { describe, expect, it } from "vitest";
import { nextSpeed, percent, sizeLabel, suggested, timeLeft, type ModelStatus } from "./models";

const model = (id: string, fits: boolean): ModelStatus => ({
  id,
  fits,
  name: id,
  size: 100,
  state: "missing",
  done: 0,
  error: null,
  memory: 8,
});

describe("translation models", () => {
  it("shows sizes and whole percents", () => {
    expect(sizeLabel(1_348_432_160)).toBe("1.3 GB");
    expect(sizeLabel(340_400_000)).toBe("340 MB");
    expect(percent(999, 1000)).toBe(99);
    expect(percent(1000, 1000)).toBe(100);
    expect(percent(0, 0)).toBe(0);
  });

  it("suggests the accurate model only where it fits", () => {
    expect(suggested([model("fast", true), model("accurate", true)])).toBe("accurate");
    expect(suggested([model("fast", true), model("accurate", false)])).toBe("fast");
    expect(suggested([])).toBeUndefined();
  });

  it("works out the time left from a steady speed", () => {
    let speed = nextSpeed(undefined, 0, 0);
    expect(timeLeft(1000, 0, speed.rate)).toBeNull();
    speed = nextSpeed(speed, 10, 1000);
    expect(speed.rate).toBe(10);
    expect(timeLeft(1810, 10, speed.rate)).toBe("3 min left");
    expect(timeLeft(100, 50, speed.rate)).toBe("less than a minute left");
    expect(timeLeft(50_410, 10, speed.rate)).toBe("1 h 24 min left");
    // A restarted download starts measuring again
    expect(nextSpeed(speed, 0, 2000).rate).toBe(0);
  });
});

describe("languages", () => {
  it("finds the computer's language by the backend's code", () => {
    expect(systemLanguage("id-ID")).toBe("id");
    expect(systemLanguage("in")).toBe("id");
    expect(systemLanguage("fil-PH")).toBe("tl");
    expect(systemLanguage("zh-Hans-CN")).toBe("zh");
  });
  it("names a language once when both names are the same", () => {
    expect(languageLabel({ code: "en", name: "English", own: "English" })).toBe("English");
    expect(languageLabel({ code: "ja", name: "Japanese", own: "日本語" })).toBe("日本語 (Japanese)");
  });
});
