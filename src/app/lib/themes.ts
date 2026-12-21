// Colour themes for the glass (macOS), picked in the Ring Workshop. Every theme stays dark
// with white text, so legibility never depends on the theme: it only colours the glass's
// shade (tint), the frost over the slices, and the accent (the hovered slice, its glow, and
// the Workshop's selected controls). A theme is two hues, or none for neutral grey / white.

export type Hues = { tint: number | null; accent: number | null };

export type Theme = { id: string; name: string; hues: Hues };

export const CUSTOM_THEME = "custom";
export const DEFAULT_THEME = "midnight";

// Around the colour wheel after the neutral one
export const THEMES: Theme[] = [
  { id: "midnight", name: "Midnight", hues: { tint: null, accent: null } },
  { id: "ocean", name: "Ocean", hues: { tint: 210, accent: 198 } },
  { id: "indigo", name: "Indigo", hues: { tint: 232, accent: 226 } },
  { id: "violet", name: "Violet", hues: { tint: 262, accent: 258 } },
  { id: "orchid", name: "Orchid", hues: { tint: 292, accent: 298 } },
  { id: "rose", name: "Rose", hues: { tint: 338, accent: 342 } },
  { id: "crimson", name: "Crimson", hues: { tint: 354, accent: 2 } },
  { id: "sunset", name: "Sunset", hues: { tint: 22, accent: 32 } },
  { id: "amber", name: "Amber", hues: { tint: 40, accent: 45 } },
  { id: "lime", name: "Lime", hues: { tint: 90, accent: 84 } },
  { id: "forest", name: "Forest", hues: { tint: 150, accent: 142 } },
  { id: "teal", name: "Teal", hues: { tint: 178, accent: 170 } },
];

/** The hues of a theme by id; a custom theme uses the hues the user set */
export function themeHues(id: string, custom: Hues): Hues {
  if (id === CUSTOM_THEME) return custom;
  return (THEMES.find((t) => t.id === id) ?? THEMES[0]).hues;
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
export function themeTokens({ tint, accent }: Hues): Record<string, string> {
  return {
    // Dark enough under white text over any desktop
    "--theme-tint-rgb": tint === null ? "16, 18, 26" : triplet(hslToRgb(tint, 0.4, 0.1)),
    // Frost over the slices: white with a breath of the theme
    "--theme-frost-rgb": tint === null ? "255, 255, 255" : triplet(hslToRgb(tint, 0.7, 0.9)),
    "--accent": accent === null ? "#ffffff" : hex(hslToRgb(accent, 0.9, 0.78)),
    "--accent-2": accent === null ? "#dfe2e8" : hex(hslToRgb(accent, 0.8, 0.64)),
    "--accent-text": accent === null ? "#1c1c1e" : hex(hslToRgb(accent, 0.6, 0.13)),
    "--accent-glow": accent === null ? "rgba(255, 255, 255, 0.35)" : `rgba(${triplet(hslToRgb(accent, 0.9, 0.7))}, 0.45)`,
  };
}

/** A swatch's look for the picker: the theme's shade with its accent */
export function swatchColors(hues: Hues) {
  const t = themeTokens(hues);
  return { tint: `rgb(${t["--theme-tint-rgb"]})`, accent: t["--accent"] };
}
