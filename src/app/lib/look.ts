// How the glass looks on macOS, set in the Ring Workshop's Ring Look section:
//   frost: how frosted the ring is, 0 (clear) to 100: its slices and the core in the middle
//   shade: how dark the Workshop's card is over its glass, 0 (see-through) to 100 (solid)
//   theme: a colour theme (themes.ts), and the two hues of the custom one
//   blur: whether the circle blurs what is behind it (Regular glass) or bends it (Clear)

import { setBlurBehind } from "./glass";
import { IS_MAC } from "../../shared/platform";
import { CHRISTMAS_THEME, CUSTOM_THEME, DEFAULT_THEME, THEMES, themeHues, themeTokens, themeTone } from "./themes";

export type CustomHues = { tint: number; accent: number };
export type Look = { frost: number; shade: number; theme: string; custom: CustomHues; blur: boolean };

const STORAGE_KEY = "flipfile.look.v1";
export const DEFAULT_LOOK: Look = {
  frost: 55,
  shade: 35,
  theme: DEFAULT_THEME,
  custom: { tint: 190, accent: 172 },
  // On, so a busy window behind (a page of text) never crosses the labels
  blur: true,
};

// White laid over a slice at frost 100
const MAX_FROST_ALPHA = 0.4;

export const clampLevel = (n: number) => Math.round(Math.min(100, Math.max(0, n)));

/**
 * The white over the slices and the core (Back / More a touch lighter, the lobby's
 * categories a touch stronger), and the dark band, core shade and halo that keep the white
 * text readable on it. The core's shade never goes fully clear: its text is the largest,
 * and it would vanish over a bright window.
 */
export function frostAlphas(frost: number) {
  const t = clampLevel(frost) / 100;
  const a = t * MAX_FROST_ALPHA;
  return {
    slice: a,
    nav: a * 0.75,
    category: Math.min(1, a * 1.25),
    band: 0.3 + t * 0.3,
    core: 0.4 + t * 0.3,
    halo: 0.35 + t * 0.35,
  };
}

/** The Workshop card's shade over its glass, and the cards inside it a step darker */
export function shadeAlphas(shade: number) {
  const t = clampLevel(shade) / 100;
  return { panel: 0.1 + t * 0.8, cards: 0.15 + t * 0.4 };
}

export const clampHue = (n: number) => Math.round(((n % 360) + 360) % 360);

/** Hands the theme's colours and the alphas to the stylesheets as custom properties */
export function applyLook({ frost, shade, theme, custom, blur }: Look) {
  const f = frostAlphas(frost);
  const s = shadeAlphas(shade);
  document.documentElement.dataset.theme = theme;
  const root = document.documentElement.style;
  for (const [name, value] of Object.entries(themeTokens(themeHues(theme, custom), themeTone(theme)))) root.setProperty(name, value);
  root.setProperty("--slice-frost", f.slice.toFixed(3));
  root.setProperty("--slice-frost-nav", f.nav.toFixed(3));
  root.setProperty("--slice-frost-category", f.category.toFixed(3));
  root.setProperty("--slice-band", f.band.toFixed(3));
  root.setProperty("--core-shade", f.core.toFixed(3));
  root.setProperty("--slice-halo", f.halo.toFixed(3));
  root.setProperty("--panel-shade", s.panel.toFixed(3));
  root.setProperty("--panel-card-shade", s.cards.toFixed(3));
  setBlurBehind(blur);
}

const finite = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);
const level = (v: unknown, fallback: number) => (finite(v) ? clampLevel(v) : fallback);
const hue = (v: unknown, fallback: number) => (finite(v) ? clampHue(v) : fallback);
const knownTheme = (v: unknown) =>
  typeof v === "string" && (v === CUSTOM_THEME || THEMES.some((t) => t.id === v)) ? v : DEFAULT_LOOK.theme;

/** Reads a stored look; anything missing, unknown or not a number takes its default */
export function parseLook(raw: string | null): Look {
  if (!raw) return DEFAULT_LOOK;
  try {
    const stored = JSON.parse(raw) as { [K in keyof Look]?: unknown } | null;
    const custom = (stored?.custom ?? null) as { tint?: unknown; accent?: unknown } | null;
    return {
      frost: level(stored?.frost, DEFAULT_LOOK.frost),
      shade: level(stored?.shade, DEFAULT_LOOK.shade),
      theme: knownTheme(stored?.theme),
      custom: {
        tint: hue(custom?.tint, DEFAULT_LOOK.custom.tint),
        accent: hue(custom?.accent, DEFAULT_LOOK.custom.accent),
      },
      blur: typeof stored?.blur === "boolean" ? stored.blur : DEFAULT_LOOK.blur,
    };
  } catch {
    return DEFAULT_LOOK;
  }
}

// Christmas 2026: the first launch of a version with the Christmas theme puts it on, once.
// Whatever is picked after that stays, and from January 7 nothing happens any more.
const GREETED_KEY = "flipfile.christmas.2026";
const SEASON_END = new Date(2027, 0, 7);

export const christmasGreeting = (look: Look, greeted: boolean, now: Date): Look =>
  greeted || now >= SEASON_END ? look : { ...look, theme: CHRISTMAS_THEME };

export function loadLook(): Look {
  try {
    const stored = parseLook(localStorage.getItem(STORAGE_KEY));
    // Only a Mac has the theme picker to change it back
    if (!IS_MAC) return stored;
    const look = christmasGreeting(stored, localStorage.getItem(GREETED_KEY) !== null, new Date());
    if (look !== stored) {
      // Kept before it is marked as done, so it is never marked without being on
      localStorage.setItem(STORAGE_KEY, JSON.stringify(look));
      localStorage.setItem(GREETED_KEY, "1");
    }
    return look;
  } catch {
    return DEFAULT_LOOK;
  }
}

export function saveLook(look: Look) {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(look));
  } catch {
    // Not remembered this time: the default look comes back next time
  }
}
