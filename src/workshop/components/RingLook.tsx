import type { CSSProperties } from "react";
import { DEFAULT_LOOK, type Look } from "../../app/lib/look";
import { CUSTOM_THEME, THEMES, swatchColors, type Hues } from "../../app/lib/themes";
import { cls } from "../../shared/cls";

type Props = {
  look: Look;
  onLook: (look: Look) => void;
};

type SliderProps = {
  label: string;
  value: number;
  /** Words under the track's two ends */
  ends?: [string, string];
  onChange: (value: number) => void;
  onReset: () => void;
  /** A hue (0..359 on a rainbow track) instead of a 0..100 level */
  hue?: boolean;
};

/** A 0..100 level or a hue; double-click to reset */
function LookSlider({ label, value, ends, onChange, onReset, hue = false }: SliderProps) {
  return (
    <label className={cls("ws-look-slider", hue && "hue")} onDoubleClick={onReset} title="Double-click to reset">
      <span className="ws-look-row">
        <span>{label}</span>
        <span className="ws-look-value">{hue ? `${value}°` : `${value}%`}</span>
      </span>
      <input
        type="range"
        min={0}
        max={hue ? 359 : 100}
        step={1}
        value={value}
        onChange={(e) => onChange(Number(e.target.value))}
      />
      {ends && (
        <span className="ws-look-row ws-look-ends" aria-hidden="true">
          <span>{ends[0]}</span>
          <span>{ends[1]}</span>
        </span>
      )}
    </label>
  );
}

type SwatchProps = { name: string; hues: Hues; active: boolean; onPick: () => void; custom?: boolean };

/** One theme in the picker: its shade with a dot of its accent */
function Swatch({ name, hues, active, onPick, custom = false }: SwatchProps) {
  const { tint, accent } = swatchColors(hues);
  const style = { "--swatch-tint": tint, "--swatch-accent": accent } as CSSProperties;
  return (
    <button
      type="button"
      className={cls("ws-theme", active && "active", custom && "custom")}
      style={style}
      onClick={onPick}
      aria-pressed={active}
    >
      <span className="ws-theme-chip" aria-hidden="true" />
      <span className="ws-theme-name">{name}</span>
    </button>
  );
}

/** Step 4: how the glass looks (macOS): a colour theme, the slices' frost and the Workshop card's shade */
export default function RingLook({ look, onLook }: Props) {
  const changed =
    look.frost !== DEFAULT_LOOK.frost || look.shade !== DEFAULT_LOOK.shade || look.theme !== DEFAULT_LOOK.theme;
  const custom = look.theme === CUSTOM_THEME;
  const setCustom = (hues: Partial<Look["custom"]>) => onLook({ ...look, custom: { ...look.custom, ...hues } });
  return (
    <div className="ws-look">
      <div className="ws-look-head">
        <div className="ws-workbench-title-group">
          <span className="ws-section-label">4. Ring Look</span>
          <span className="ws-workbench-hint">Colours and glass. The center of the ring stays clear.</span>
        </div>
        {changed && (
          <button
            type="button"
            className="ws-btn ws-btn-ghost ws-btn-sm"
            onClick={() => onLook(DEFAULT_LOOK)}
            title="Back to the default look"
          >
            Reset Default
          </button>
        )}
      </div>

      <div className="ws-themes" role="group" aria-label="Theme">
        {THEMES.map((t) => (
          <Swatch
            key={t.id}
            name={t.name}
            hues={t.hues}
            active={look.theme === t.id}
            onPick={() => onLook({ ...look, theme: t.id })}
          />
        ))}
        <Swatch
          name="Custom"
          hues={look.custom}
          active={custom}
          onPick={() => onLook({ ...look, theme: CUSTOM_THEME })}
          custom
        />
      </div>

      {custom && (
        <div className="ws-look-sliders">
          <LookSlider
            label="Glass color"
            value={look.custom.tint}
            onChange={(tint) => setCustom({ tint })}
            onReset={() => setCustom({ tint: DEFAULT_LOOK.custom.tint })}
            hue
          />
          <LookSlider
            label="Accent color"
            value={look.custom.accent}
            onChange={(accent) => setCustom({ accent })}
            onReset={() => setCustom({ accent: DEFAULT_LOOK.custom.accent })}
            hue
          />
        </div>
      )}

      <div className="ws-look-sliders">
        <LookSlider
          label="Slice frost"
          value={look.frost}
          ends={["Clear", "Frosted"]}
          onChange={(frost) => onLook({ ...look, frost })}
          onReset={() => onLook({ ...look, frost: DEFAULT_LOOK.frost })}
        />
        <LookSlider
          label="Panel shade"
          value={look.shade}
          ends={["See-through", "Solid"]}
          onChange={(shade) => onLook({ ...look, shade })}
          onReset={() => onLook({ ...look, shade: DEFAULT_LOOK.shade })}
        />
      </div>
    </div>
  );
}
