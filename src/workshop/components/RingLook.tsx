import { useState, type CSSProperties, type ReactNode } from "react";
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
import { DEFAULT_UI_SIZE, type UiSize } from "../../shared/uiSize";
import SizeSlider from "./SizeSlider";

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

type SwatchProps = { name: string; hues: Hues; tone?: Tone; active: boolean; onPick: () => void; onPoint: (name: string | null) => void; custom?: boolean };

/** One theme in the picker: its shade with a dot of its accent. The card's heading names it */
function Swatch({ name, hues, tone, active, onPick, onPoint, custom = false }: SwatchProps) {
  const { tint, accent } = swatchColors(hues, tone);
  const style = { "--swatch-tint": tint, "--swatch-accent": accent } as CSSProperties;
  return (
    <button
      type="button"
      className={cls("ws-theme", active && "active", custom && "custom")}
      style={style}
      onClick={onPick}
      onMouseEnter={() => onPoint(name)}
      onMouseLeave={() => onPoint(null)}
      onFocus={() => onPoint(name)}
      onBlur={() => onPoint(null)}
      aria-label={name}
      aria-pressed={active}
    >
      <span className="ws-theme-chip" aria-hidden="true" />
    </button>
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

type CardProps = { title: string; aside?: ReactNode; snow: number; children: ReactNode };

/** One card of the Look page: a heading (with what is chosen, or Reset, on its right), then its controls */
function LookCard({ title, aside, snow, children }: CardProps) {
  return (
    <section className="ws-card ws-look" aria-label={title}>
      <SnowTop from={snow} />
      <div className="ws-card-head">
        <span className="ws-section-label">{title}</span>
        {aside}
      </div>
      {children}
    </section>
  );
}

/** How the ring looks and responds: its size and how fast rooms open everywhere, and on macOS its colour theme and glass */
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
  const resetButton = changed && (
    <button
      type="button"
      className="ws-btn ws-btn-ghost ws-btn-sm"
      onClick={reset}
      title="Put everything on this page back to its default"
    >
      Reset look
    </button>
  );
  return (
    <>
      {glass && look && <ThemeCard look={look} onLook={glass.onChange} reset={resetButton} />}
      <div className="ws-look-pair">
        <LookCard title="Size and speed" aside={!glass && resetButton} snow={310}>
          <SizeSlider size={size} onSize={onSize} />
          <RoomDwellSlider ms={roomDwell} onMs={onRoomDwell} />
        </LookCard>
        {glass && look && <GlassCard look={look} onLook={glass.onChange} />}
      </div>
    </>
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
function ThemeCard({ look, onLook, reset }: GroupProps & { reset: ReactNode }) {
  const [pointed, setPointed] = useState<string | null>(null);
  const custom = look.theme === CUSTOM_THEME;
  const setCustom = (hues: Partial<Look["custom"]>) => onLook({ ...look, custom: { ...look.custom, ...hues } });
  const current = custom ? "Custom" : (THEMES.find((t) => t.id === look.theme)?.name ?? "");
  return (
    <LookCard
      title="Theme"
      aside={
        <>
          <span className="ws-theme-name">{pointed ?? current}</span>
          {reset}
        </>
      }
      snow={0}
    >
      <div className="ws-themes" role="group" aria-label="Theme">
        {THEMES.filter((t) => !t.seasonal).map((t) => (
          <Swatch
            key={t.id}
            name={t.name}
            hues={t.hues}
            tone={t.tone}
            active={look.theme === t.id}
            onPick={() => onLook({ ...look, theme: t.id })}
            onPoint={setPointed}
          />
        ))}
        <Swatch
          name="Custom"
          hues={look.custom}
          active={custom}
          onPick={() => onLook({ ...look, theme: CUSTOM_THEME })}
          onPoint={setPointed}
          custom
        />
      </div>
      <ChristmasCard active={look.theme === CHRISTMAS_THEME} onPick={() => onLook({ ...look, theme: CHRISTMAS_THEME })} />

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
    </LookCard>
  );
}

/** What is behind the circle, its frost and the Workshop card's shade (macOS, native glass) */
function GlassCard({ look, onLook }: GroupProps) {
  return (
    <LookCard title="Glass" snow={705}>
      <BehindPicker blur={look.blur} onBlur={(blur) => onLook({ ...look, blur })} />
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
    </LookCard>
  );
}
