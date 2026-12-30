import type { CSSProperties, ReactNode } from "react";
import { DEFAULT_LOOK, type Look } from "../../app/lib/look";
import {
  DEFAULT_ROOM_DWELL,
  ROOM_DWELL_MAX,
  ROOM_DWELL_MIN,
  ROOM_DWELL_STEP,
  formatRoomDwell,
} from "../../app/lib/roomDwell";
import { CHRISTMAS_THEME, CUSTOM_THEME, THEMES, swatchColors, type Hues, type Tone } from "../../app/lib/themes";
import ChristmasCard from "../../christmas/ChristmasCard";
import { SnowTop } from "../../christmas/WorkshopDecor";
import { cls } from "../../shared/cls";
import { DEFAULT_UI_SIZE, UI_SIZE_MAX, UI_SIZE_MIN, type UiSize } from "../../shared/uiSize";

type Props = {
  /** The glass look; only where the ring has native glass (macOS) */
  look?: { value: Look; onChange: (look: Look) => void };
  size: UiSize;
  onSize: (size: UiSize) => void;
  /** How long to point at a room before it opens, in ms */
  roomDwell: number;
  onRoomDwell: (ms: number) => void;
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

type SwatchProps = { name: string; hues: Hues; tone?: Tone; active: boolean; onPick: () => void; custom?: boolean };

/** One theme in the picker: its shade with a dot of its accent */
function Swatch({ name, hues, tone, active, onPick, custom = false }: SwatchProps) {
  const { tint, accent } = swatchColors(hues, tone);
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

/** How large the circle and its labels are drawn, as the slider moves; double-click to reset */
function SizeSlider({ size, onSize }: { size: UiSize; onSize: (size: UiSize) => void }) {
  return (
    <label
      className="ws-look-slider"
      onDoubleClick={() => onSize(DEFAULT_UI_SIZE)}
      title={`Double-click to reset to ${DEFAULT_UI_SIZE}%`}
    >
      <span className="ws-look-row">
        <span>Ring size</span>
        <span className="ws-look-value">{size}%</span>
      </span>
      <input
        type="range"
        min={UI_SIZE_MIN}
        max={UI_SIZE_MAX}
        step={1}
        value={size}
        onChange={(e) => onSize(Number(e.target.value))}
      />
      <span className="ws-look-row ws-look-ends" aria-hidden="true">
        <span>Smaller</span>
        <span>Larger</span>
      </span>
    </label>
  );
}

/** How long to point at a room (or "Back") before it opens; double-click to reset */
function RoomDwellSlider({ ms, onMs }: { ms: number; onMs: (ms: number) => void }) {
  return (
    <label
      className="ws-look-slider"
      onDoubleClick={() => onMs(DEFAULT_ROOM_DWELL)}
      title={`Double-click to reset to ${formatRoomDwell(DEFAULT_ROOM_DWELL)}`}
    >
      <span className="ws-look-row">
        <span>Hold before a room opens</span>
        <span className="ws-look-value ws-dwell-value">
          {/* The ring that fills while waiting, at the chosen speed */}
          <svg className="ws-dwell-preview" viewBox="-8 -8 16 16" style={{ "--dwell": `${ms}ms` } as CSSProperties} aria-hidden="true">
            <circle className="track" r={6} />
            <circle className="bar" r={6} pathLength={1} />
          </svg>
          {formatRoomDwell(ms)}
        </span>
      </span>
      <input
        type="range"
        min={ROOM_DWELL_MIN}
        max={ROOM_DWELL_MAX}
        step={ROOM_DWELL_STEP}
        value={ms}
        onChange={(e) => onMs(Number(e.target.value))}
        aria-valuetext={formatRoomDwell(ms)}
      />
      <span className="ws-look-row ws-look-ends" aria-hidden="true">
        <span>Faster</span>
        <span>Slower</span>
      </span>
    </label>
  );
}

/** One group in Ring Look: a small heading (with what is chosen on its right), then its controls */
function LookGroup({ title, aside, children }: { title: string; aside?: string; children: ReactNode }) {
  return (
    <section className="ws-look-group" aria-label={title}>
      <div className="ws-look-group-head">
        <span className="ws-look-group-title">{title}</span>
        {aside && <span className="ws-look-group-aside">{aside}</span>}
      </div>
      {children}
    </section>
  );
}

/** Step 4: how the ring looks and responds: its size and how fast rooms open everywhere, and on macOS its colour theme and glass */
export default function RingLook({ look: glass, size, onSize, roomDwell, onRoomDwell }: Props) {
  const look = glass?.value;
  const lookChanged =
    !!look &&
    (look.frost !== DEFAULT_LOOK.frost ||
      look.shade !== DEFAULT_LOOK.shade ||
      look.theme !== DEFAULT_LOOK.theme ||
      look.blur !== DEFAULT_LOOK.blur);
  const changed = lookChanged || size !== DEFAULT_UI_SIZE || roomDwell !== DEFAULT_ROOM_DWELL;
  const reset = () => {
    if (lookChanged) glass?.onChange(DEFAULT_LOOK);
    if (size !== DEFAULT_UI_SIZE) onSize(DEFAULT_UI_SIZE);
    if (roomDwell !== DEFAULT_ROOM_DWELL) onRoomDwell(DEFAULT_ROOM_DWELL);
  };
  return (
    <div className="ws-look">
      <SnowTop from={705} />
      <div className="ws-look-head">
        <div className="ws-workbench-title-group">
          <span className="ws-section-label">4. Ring Look</span>
          <span className="ws-workbench-hint">
            {glass ? "Size, speed, colours and glass, for the whole circle." : "How large the circle is, and how fast its rooms open."}
          </span>
        </div>
        {changed && (
          <button
            type="button"
            className="ws-btn ws-btn-ghost ws-btn-sm"
            onClick={reset}
            title="Back to the default look"
          >
            Reset Default
          </button>
        )}
      </div>

      <LookGroup title="Size">
        <SizeSlider size={size} onSize={onSize} />
      </LookGroup>

      <LookGroup title="Speed">
        <RoomDwellSlider ms={roomDwell} onMs={onRoomDwell} />
      </LookGroup>

      {glass && look && (
        <>
          <ThemeGroup look={look} onLook={glass.onChange} />
          <GlassGroup look={look} onLook={glass.onChange} />
        </>
      )}
    </div>
  );
}

/** What the circle's glass does with the window behind it */
function BehindPicker({ blur, onBlur }: { blur: boolean; onBlur: (blur: boolean) => void }) {
  const options = [
    { value: true, label: "Blurred", title: "Blur what is behind the circle, so text behind it never crosses its labels" },
    { value: false, label: "Clear", title: "Clear glass: what is behind stays sharp" },
  ];
  return (
    <div className="ws-look-behind">
      <span className="ws-look-label">Behind the circle</span>
      <div className="ws-size-group" role="group" aria-label="Behind the circle">
        {options.map((o) => (
          <button
            key={o.label}
            type="button"
            className={cls("ws-size-btn", blur === o.value && "active")}
            onClick={() => onBlur(o.value)}
            aria-pressed={blur === o.value}
            title={o.title}
          >
            {o.label}
          </button>
        ))}
      </div>
    </div>
  );
}

type GroupProps = { look: Look; onLook: (look: Look) => void };

/** The colour themes in an even grid, and the custom theme's two hues (macOS, native glass) */
function ThemeGroup({ look, onLook }: GroupProps) {
  const custom = look.theme === CUSTOM_THEME;
  const setCustom = (hues: Partial<Look["custom"]>) => onLook({ ...look, custom: { ...look.custom, ...hues } });
  const current = custom ? "Custom" : (THEMES.find((t) => t.id === look.theme)?.name ?? "");
  return (
    <LookGroup title="Theme" aside={current}>
      <ChristmasCard active={look.theme === CHRISTMAS_THEME} onPick={() => onLook({ ...look, theme: CHRISTMAS_THEME })} />
      <div className="ws-themes" role="group" aria-label="Theme">
        {THEMES.filter((t) => !t.seasonal).map((t) => (
          <Swatch
            key={t.id}
            name={t.name}
            hues={t.hues}
            tone={t.tone}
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
    </LookGroup>
  );
}

/** What is behind the circle, its frost and the Workshop card's shade (macOS, native glass) */
function GlassGroup({ look, onLook }: GroupProps) {
  return (
    <LookGroup title="Glass">
      <BehindPicker blur={look.blur} onBlur={(blur) => onLook({ ...look, blur })} />
      <div className="ws-look-sliders">
        <LookSlider
          label="Frost"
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
    </LookGroup>
  );
}
