import { describe, expect, it } from "vitest";
import { passwordBits, strengthOf } from "./strength";

describe("strengthOf", () => {
  it("is empty without a password", () => {
    expect(strengthOf("")).toEqual({ fill: 0, label: "" });
  });

  it("calls short and patterned passwords weak", () => {
    expect(strengthOf("1234").label).toBe("Weak");
    expect(strengthOf("aaaaaaaa").label).toBe("Weak");
    expect(strengthOf("abcdefgh").label).toBe("Weak");
  });

  it("rises with length and mixed characters", () => {
    expect(strengthOf("sunflower").label).toBe("Fair");
    expect(strengthOf("Sunflower-42").label).toBe("Strong");
    expect(strengthOf("correct horse battery staple").label).toBe("Very strong");
  });

  it("never fills past the whole circle", () => {
    expect(strengthOf("x".repeat(10) + "Qz!9".repeat(40)).fill).toBe(1);
  });

  it("counts characters, not UTF-16 units", () => {
    expect(passwordBits("é")).toBeCloseTo(Math.log2(100));
  });
});
