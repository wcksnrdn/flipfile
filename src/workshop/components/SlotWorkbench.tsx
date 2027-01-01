import type { ReactNode } from "react";
import { SnowTop } from "../../christmas/WorkshopDecor";
import type { PressChip } from "../hooks/useChipPress";
import { getCatalogItem, MIN_RING_SLOTS } from "../workshop";

type Props = {
  slots: string[];
  onRemove: (index: number) => void;
  onPressChip: PressChip;
  /** Above the slots: the room's rings to pick from */
  children?: ReactNode;
};

/** The ring's slots in order, always one row. Also a drop zone for chips (see useChipDrag) */
export default function SlotWorkbench({ slots, onRemove, onPressChip, children }: Props) {
  const removable = slots.length > MIN_RING_SLOTS;
  return (
    <section className="ws-card ws-workbench" data-drop-zone="workbench" aria-label="On the ring">
      <SnowTop from={0} />
      {children}
      <div className="ws-slot-list">
        {slots.map((id, idx) => {
          const entry = getCatalogItem(id);
          if (!entry) return null;
          return (
            <div
              key={`${id}-${idx}`}
              className="ws-slot-chip"
              data-slot-index={idx}
              onPointerDown={(e) => onPressChip(e, entry, idx)}
              title={`${entry.title}. Drag to reorder.`}
            >
              <span className="ws-slot-label">
                {entry.label}
                {entry.sub && <small> {entry.sub}</small>}
              </span>
              {removable && (
                <button
                  type="button"
                  className="ws-slot-remove"
                  onPointerDown={(e) => e.stopPropagation()}
                  onClick={() => onRemove(idx)}
                  aria-label={`Remove ${entry.label}`}
                >
                  ×
                </button>
              )}
            </div>
          );
        })}
      </div>
    </section>
  );
}
