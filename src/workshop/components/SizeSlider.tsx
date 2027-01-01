import { useRef, useState, type PointerEvent } from "react";
import { cls } from "../../shared/cls";
import { DEFAULT_UI_SIZE, UI_SIZE_MAX, UI_SIZE_MIN, uiSize, type UiSize } from "../../shared/uiSize";
import { sizeAt, type SizeTrack } from "../sizeDrag";
import { PANEL_RING_SIDE } from "../workshopWindow";

// The thumb's width (.ws-look-slider in styles/look.css), about: a press within it is a grab
const THUMB = 16;

/**
 * How large the circle and its labels are drawn, as the slider moves; double-click to reset.
 * The panel this is in moves with the circle's size, so the pointer is followed here (see
 * sizeDrag.ts); the range input under it draws the slider and takes the keyboard.
 */
export default function SizeSlider({ size, onSize }: { size: UiSize; onSize: (size: UiSize) => void }) {
  const input = useRef<HTMLInputElement>(null);
  const drag = useRef<{ track: SizeTrack; grab: number; last: UiSize } | null>(null);
  const [dragging, setDragging] = useState(false);

  const follow = (x: number) => {
    const d = drag.current;
    if (!d) return;
    const next = sizeAt(x - d.grab, d.track, d.last);
    if (next === d.last) return;
    d.last = next;
    onSize(next);
  };

  const onPointerDown = (e: PointerEvent<HTMLElement>) => {
    if (e.button !== 0 || !input.current) return;
    e.preventDefault();
    e.currentTarget.setPointerCapture(e.pointerId);
    input.current.focus({ preventScroll: true });
    const box = input.current.getBoundingClientRect();
    const track = { start: box.left + THUMB / 2, travel: box.width - THUMB, drawn: uiSize(), shift: PANEL_RING_SIDE / 100 };
    const thumb = track.start + (track.travel * (size - UI_SIZE_MIN)) / (UI_SIZE_MAX - UI_SIZE_MIN);
    const off = e.clientX - thumb;
    // Held where it was grabbed; a press elsewhere on the track brings the thumb there
    const grabbed = Math.abs(off) <= THUMB / 2 + 2;
    drag.current = { track, grab: grabbed ? off : 0, last: size };
    setDragging(true);
    if (!grabbed) follow(e.clientX);
  };
  const stop = () => {
    drag.current = null;
    setDragging(false);
  };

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
      <span
        className={cls("ws-size-track", dragging && "dragging")}
        onPointerDown={onPointerDown}
        onPointerMove={(e) => follow(e.clientX)}
        onPointerUp={stop}
        onLostPointerCapture={stop}
      >
        <input
          ref={input}
          type="range"
          min={UI_SIZE_MIN}
          max={UI_SIZE_MAX}
          step={1}
          value={size}
          onChange={(e) => onSize(Number(e.target.value))}
        />
      </span>
      <span className="ws-look-row ws-look-ends" aria-hidden="true">
        <span>Smaller</span>
        <span>Larger</span>
      </span>
    </label>
  );
}
