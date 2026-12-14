import { DEFAULT_LOOK, type Look } from "../../app/lib/look";

type Props = {
  look: Look;
  onLook: (look: Look) => void;
};

type SliderProps = {
  label: string;
  value: number;
  ends: [string, string];
  onChange: (value: number) => void;
  onReset: () => void;
};

/** A 0..100 slider; double-click to reset */
function LookSlider({ label, value, ends, onChange, onReset }: SliderProps) {
  return (
    <label className="ws-look-slider" onDoubleClick={onReset} title="Double-click to reset">
      <span className="ws-look-row">
        <span>{label}</span>
        <span className="ws-look-value">{value}%</span>
      </span>
      <input type="range" min={0} max={100} step={1} value={value} onChange={(e) => onChange(Number(e.target.value))} />
      <span className="ws-look-row ws-look-ends" aria-hidden="true">
        <span>{ends[0]}</span>
        <span>{ends[1]}</span>
      </span>
    </label>
  );
}

/** Step 4: how the glass looks (macOS): the slices' frost and the Workshop card's shade */
export default function RingLook({ look, onLook }: Props) {
  const changed = look.frost !== DEFAULT_LOOK.frost || look.shade !== DEFAULT_LOOK.shade;
  return (
    <div className="ws-look">
      <div className="ws-look-head">
        <div className="ws-workbench-title-group">
          <span className="ws-section-label">4. Ring Look</span>
          <span className="ws-workbench-hint">How the glass looks. The center of the ring stays clear.</span>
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
