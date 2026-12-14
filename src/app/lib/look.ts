// How the glass looks on macOS, set in the Ring Workshop's Ring Look section:
//   frost: how frosted the ring's slices are, 0 (clear) to 100; the core always stays clear
//   shade: how dark the Workshop's card is over its glass, 0 (see-through) to 100 (solid)

export type Look = { frost: number; shade: number };

const STORAGE_KEY = "flipfile.look.v1";
export const DEFAULT_LOOK: Look = { frost: 55, shade: 35 };

// White laid over a slice at frost 100
const MAX_FROST_ALPHA = 0.4;

export const clampLevel = (n: number) => Math.round(Math.min(100, Math.max(0, n)));

/**
 * The white over the slices (Back / More a touch lighter, the lobby's categories a touch
 * stronger), and the dark band and halo that keep the white labels readable on it
 */
export function frostAlphas(frost: number) {
  const t = clampLevel(frost) / 100;
  const a = t * MAX_FROST_ALPHA;
  return { slice: a, nav: a * 0.75, category: Math.min(1, a * 1.25), band: 0.3 + t * 0.3, halo: 0.35 + t * 0.35 };
}

/** The Workshop card's shade over its glass, and the cards inside it a step darker */
export function shadeAlphas(shade: number) {
  const t = clampLevel(shade) / 100;
  return { panel: 0.1 + t * 0.8, cards: 0.15 + t * 0.4 };
}

/** Hands the alphas to the stylesheets as custom properties */
export function applyLook({ frost, shade }: Look) {
  const f = frostAlphas(frost);
  const s = shadeAlphas(shade);
  const root = document.documentElement.style;
  root.setProperty("--slice-frost", f.slice.toFixed(3));
  root.setProperty("--slice-frost-nav", f.nav.toFixed(3));
  root.setProperty("--slice-frost-category", f.category.toFixed(3));
  root.setProperty("--slice-band", f.band.toFixed(3));
  root.setProperty("--slice-halo", f.halo.toFixed(3));
  root.setProperty("--panel-shade", s.panel.toFixed(3));
  root.setProperty("--panel-card-shade", s.cards.toFixed(3));
}

const level = (v: unknown, fallback: number) => (typeof v === "number" && Number.isFinite(v) ? clampLevel(v) : fallback);

/** Reads a stored look; anything missing or not a number takes its default */
export function parseLook(raw: string | null): Look {
  if (!raw) return DEFAULT_LOOK;
  try {
    const stored = JSON.parse(raw) as Partial<Record<keyof Look, unknown>> | null;
    return {
      frost: level(stored?.frost, DEFAULT_LOOK.frost),
      shade: level(stored?.shade, DEFAULT_LOOK.shade),
    };
  } catch {
    return DEFAULT_LOOK;
  }
}

export function loadLook(): Look {
  try {
    return parseLook(localStorage.getItem(STORAGE_KEY));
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
