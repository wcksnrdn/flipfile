import { createContext, useContext } from "react";
import { CHRISTMAS_THEME } from "../app/lib/themes";

// The Christmas theme (Ring Look) dresses the circle and the Workshop up: this says
// whether it is on, for the parts that only draw their decorations then.
export const isChristmas = (theme: string) => theme === CHRISTMAS_THEME;

export const ChristmasContext = createContext(false);
export const useChristmas = () => useContext(ChristmasContext);

/** Same numbers every time for the same seed, so drawn snow and scenery never change shape */
export function seeded(seed: number) {
  let s = seed >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
