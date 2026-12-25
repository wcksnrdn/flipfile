// Colour themes for the glass (macOS), picked in the Ring Workshop. Every theme stays dark
// with white text, so legibility never depends on the theme: it only colours the glass's
// shade (tint), the frost over the slices, and the accent (the hovered slice, its glow, and
// the Workshop's selected controls). A theme is two hues, or none for neutral grey / white.

export type Hues = { tint: number | null; accent: number | null };

/** How deep a theme's colours are (saturation and the accent's lightness, 0..1), for
 *  themes that share a hue with another: wine-dark Burgundy beside Rose, brown Mocha beside
 *  Sunset. The shade's lightness is never set here, so white text always reads on it. */
export type Tone = {
  tintSat?: number;
  frostSat?: number;
  accentSat?: number;
  accentLight?: number;
  /** The text on the accent, for one too deep for the usual dark text */
  accentText?: string;
};

export type Theme = {
  id: string;
  name: string;
  hues: Hues;
  tone?: Tone;
  /** Comes with decorations of its own (src/christmas) and its own card in the picker */
  seasonal?: boolean;
};

export const CUSTOM_THEME = "custom";
export const DEFAULT_THEME = "midnight";
export const CHRISTMAS_THEME = "christmas";

// The neutral ones first, then around the colour wheel
export const THEMES: Theme[] = [
  { id: "midnight", name: "Midnight", hues: { tint: null, accent: null } },
  { id: "slate", name: "Slate", hues: { tint: 215, accent: 212 }, tone: { tintSat: 0.12, frostSat: 0.2, accentSat: 0.22 } },
  { id: "champagne", name: "Champagne", hues: { tint: 40, accent: 42 }, tone: { tintSat: 0.15, frostSat: 0.5, accentSat: 0.55, accentLight: 0.82 } },
  { id: "mocha", name: "Mocha", hues: { tint: 25, accent: 30 }, tone: { tintSat: 0.22, frostSat: 0.3, accentSat: 0.35, accentLight: 0.7 } },
  { id: "navy", name: "Navy", hues: { tint: 222, accent: 215 }, tone: { tintSat: 0.6, accentSat: 0.7, accentLight: 0.74 } },
  { id: "ocean", name: "Ocean", hues: { tint: 210, accent: 198 } },
  { id: "indigo", name: "Indigo", hues: { tint: 232, accent: 226 } },
  { id: "violet", name: "Violet", hues: { tint: 262, accent: 258 } },
  { id: "plum", name: "Plum", hues: { tint: 300, accent: 305 }, tone: { tintSat: 0.3, frostSat: 0.45, accentSat: 0.4, accentLight: 0.72 } },
  { id: "orchid", name: "Orchid", hues: { tint: 292, accent: 298 } },
  { id: "sakura", name: "Sakura", hues: { tint: 335, accent: 330 }, tone: { tintSat: 0.3, frostSat: 0.9, accentSat: 0.8, accentLight: 0.86 } },
  { id: "rose", name: "Rose", hues: { tint: 338, accent: 342 } },
  { id: "burgundy", name: "Burgundy", hues: { tint: 345, accent: 350 }, tone: { tintSat: 0.6, frostSat: 0.45, accentSat: 0.55, accentLight: 0.7 } },
  { id: "crimson", name: "Crimson", hues: { tint: 354, accent: 2 } },
  { id: "copper", name: "Copper", hues: { tint: 18, accent: 20 }, tone: { tintSat: 0.45, frostSat: 0.6, accentSat: 0.6, accentLight: 0.62 } },
  { id: "sunset", name: "Sunset", hues: { tint: 22, accent: 32 } },
  { id: "amber", name: "Amber", hues: { tint: 40, accent: 45 } },
  { id: "gold", name: "Gold", hues: { tint: 45, accent: 46 }, tone: { tintSat: 0.45, frostSat: 0.8, accentSat: 0.85, accentLight: 0.62 } },
  { id: "olive", name: "Olive", hues: { tint: 68, accent: 72 }, tone: { tintSat: 0.3, frostSat: 0.4, accentSat: 0.45, accentLight: 0.66 } },
  { id: "lime", name: "Lime", hues: { tint: 90, accent: 84 } },
  { id: "emerald", name: "Emerald", hues: { tint: 145, accent: 148 }, tone: { tintSat: 0.55, accentSat: 0.75, accentLight: 0.62 } },
  { id: "forest", name: "Forest", hues: { tint: 150, accent: 142 } },
  { id: "teal", name: "Teal", hues: { tint: 178, accent: 170 } },
  {
    id: CHRISTMAS_THEME,
    name: "Christmas",
    hues: { tint: 160, accent: 354 },
    tone: { tintSat: 0.6, frostSat: 0.5, accentSat: 0.72, accentLight: 0.5, accentText: "#ffffff" },
    seasonal: true,
  },
];

/** The hues of a theme by id; a custom theme uses the hues the user set */
export function themeHues(id: string, custom: Hues): Hues {
  if (id === CUSTOM_THEME) return custom;
  return (THEMES.find((t) => t.id === id) ?? THEMES[0]).hues;
}

/** A theme's tone by id; a custom theme (and most themes) use the default one */
export function themeTone(id: string): Tone {
  return THEMES.find((t) => t.id === id)?.tone ?? {};
}

type Rgb = [number, number, number];

/** HSL (hue in degrees, saturation and lightness 0..1) to 0..255 RGB */
export function hslToRgb(h: number, s: number, l: number): Rgb {
  const k = (n: number) => (n + h / 30) % 12;
  const a = s * Math.min(l, 1 - l);
  const f = (n: number) => l - a * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1));
  return [f(0), f(8), f(4)].map((v) => Math.round(v * 255)) as Rgb;
}

const triplet = (rgb: Rgb) => rgb.join(", ");
const hex = (rgb: Rgb) => `#${rgb.map((v) => v.toString(16).padStart(2, "0")).join("")}`;

/** The custom properties a theme sets: base.css, glass.css, ring.css and the Workshop read them */
export function themeTokens({ tint, accent }: Hues, tone: Tone = {}): Record<string, string> {
  const { tintSat = 0.4, frostSat = 0.7, accentSat = 0.9, accentLight = 0.78, accentText } = tone;
  return {
    // Dark enough under white text over any desktop: the lightness stays 0.1 for every theme
    "--theme-tint-rgb": tint === null ? "16, 18, 26" : triplet(hslToRgb(tint, tintSat, 0.1)),
    // Frost over the slices: white with a breath of the theme
    "--theme-frost-rgb": tint === null ? "255, 255, 255" : triplet(hslToRgb(tint, frostSat, 0.9)),
    "--accent": accent === null ? "#ffffff" : hex(hslToRgb(accent, accentSat, accentLight)),
    "--accent-2": accent === null ? "#dfe2e8" : hex(hslToRgb(accent, accentSat * 0.9, accentLight - 0.14)),
    "--accent-text": accentText ?? (accent === null ? "#1c1c1e" : hex(hslToRgb(accent, 0.6, 0.13))),
    "--accent-glow":
      accent === null ? "rgba(255, 255, 255, 0.35)" : `rgba(${triplet(hslToRgb(accent, accentSat, accentLight - 0.08))}, 0.45)`,
  };
}

/** A swatch's look for the picker: the theme's shade with its accent */
export function swatchColors(hues: Hues, tone?: Tone) {
  const t = themeTokens(hues, tone);
  return { tint: `rgb(${t["--theme-tint-rgb"]})`, accent: t["--accent"] };
}
